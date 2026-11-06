import { useCallback, useEffect, useRef, useState } from "react";
import { errorText } from "./api";

export const LOAD_TIMEOUT_MS = 15_000;
const TIMEOUT_MESSAGE = "Het laden duurt te lang. Het vorige verzoek kan nog bezig zijn.";

/** Een schermdeadline annuleert de onderliggende native opdracht niet. */
export function withLoadDeadline<T>(promise: Promise<T>, timeoutMs = LOAD_TIMEOUT_MS): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(TIMEOUT_MESSAGE)), timeoutMs);
    promise.then(
      (value) => { clearTimeout(timer); resolve(value); },
      (error) => { clearTimeout(timer); reject(error); },
    );
  });
}

interface Flight<T> {
  generation: number;
  expired: boolean;
  result: Promise<T | null>;
  finish: (value: T | null) => void;
  timer?: ReturnType<typeof setTimeout>;
}

/** Eén native aanvraag tegelijk; een trage opdracht mag geen pollingwachtrij vormen. */
export function usePolled<T>(load: () => Promise<T>, intervalMs = 5000, timeoutMs = LOAD_TIMEOUT_MS) {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const active = useRef(false);
  const generation = useRef(0);
  const flight = useRef<Flight<T> | null>(null);
  const failures = useRef(0);
  const nextPoll = useRef(0);
  const current = useRef({ load, intervalMs, timeoutMs });
  current.current = { load, intervalMs, timeoutMs };

  const reload = useCallback((): Promise<T | null> => {
    if (!active.current) return Promise.resolve(null);
    if (flight.current) return flight.current.result;
    const config = current.current;
    const op: Flight<T> = { generation: generation.current, expired: false, result: Promise.resolve(null), finish: () => undefined };
    op.result = new Promise<T | null>((resolve) => { op.finish = resolve; });
    flight.current = op;
    setLoading(true);
    const isCurrent = () => active.current && generation.current === op.generation;
    const backoff = () => Math.min(Math.max(1, config.intervalMs) * 2 ** Math.min(Math.max(0, failures.current - 1), 4), Math.max(60_000, config.intervalMs));
    op.timer = setTimeout(() => {
      op.expired = true;
      if (isCurrent()) {
        failures.current += 1;
        nextPoll.current = Date.now() + backoff();
        setError(TIMEOUT_MESSAGE);
      }
      // De schermwacht eindigt, maar flight blijft bezet tot de echte opdracht eindigt.
      op.finish(null);
    }, Math.max(1, config.timeoutMs));

    const settle = (value: T | null, failure?: unknown) => {
      clearTimeout(op.timer);
      if (flight.current === op) flight.current = null;
      if (active.current) setLoading(false);
      if (isCurrent() && !op.expired) {
        if (failure !== undefined) {
          failures.current += 1;
          nextPoll.current = Date.now() + backoff();
          setError(errorText(failure));
        } else {
          failures.current = 0;
          nextPoll.current = Date.now() + config.intervalMs;
          setData(value);
          setError(null);
        }
      } else if (isCurrent() && op.expired) {
        // Geen late data publiceren en ook na een late afronding rustig opnieuw proberen.
        nextPoll.current = Math.max(nextPoll.current, Date.now() + backoff());
      }
      op.finish(op.expired ? null : value);
    };
    Promise.resolve().then(() => {
      if (!isCurrent()) throw new Error("Geannuleerde schermaanvraag");
      return config.load();
    }).then((value) => settle(value), (failure) => settle(null, failure));
    return op.result;
  }, []);

  useEffect(() => {
    active.current = true;
    generation.current += 1;
    failures.current = 0;
    nextPoll.current = 0;
    setLoading(flight.current !== null);
    if (flight.current) {
      // Een loaderwijziging annuleert geen al verstuurde native opdracht. Geef ook
      // het nieuwe scherm een deadline terwijl het op die oude opdracht wacht.
      const blocked = flight.current;
      const currentGeneration = generation.current;
      blocked.timer = setTimeout(() => {
        if (active.current && generation.current === currentGeneration && flight.current === blocked) {
          setError(TIMEOUT_MESSAGE);
        }
      }, Math.max(1, timeoutMs));
    } else {
      void reload();
    }
    // Wachtte dit scherm op een oude aanvraag (bijv. na een tweede mount), dan meteen opnieuw laden
    // zodra die klaar is, in plaats van een hele pollingronde te wachten.
    const waiting = flight.current
      ? setInterval(() => {
          if (!flight.current) {
            clearInterval(waiting);
            void reload();
          }
        }, 50)
      : undefined;
    const timer = setInterval(() => {
      if (!flight.current && Date.now() >= nextPoll.current) void reload();
    }, Math.max(1, intervalMs));
    return () => {
      active.current = false;
      generation.current += 1;
      clearInterval(timer);
      if (waiting) clearInterval(waiting);
      if (flight.current) {
        flight.current.expired = true;
        clearTimeout(flight.current.timer);
        flight.current.finish(null);
      }
    };
  }, [load, intervalMs, timeoutMs, reload]);

  return { data, error, reload, loading };
}

