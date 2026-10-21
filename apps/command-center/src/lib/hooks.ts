import { useCallback, useEffect, useState } from "react";
import { errorText } from "./api";

/**
 * Laadt gegevens en ververst ze elke `intervalMs` (de agent-runtime werkt op de
 * achtergrond verder). Geeft ook een `reload` voor direct verversen na een actie.
 */
export function usePolled<T>(load: () => Promise<T>, intervalMs = 5000) {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    try {
      setData(await load());
      setError(null);
    } catch (e) {
      setError(errorText(e));
    }
  }, [load]);

  useEffect(() => {
    void reload();
    const id = setInterval(() => void reload(), intervalMs);
    return () => clearInterval(id);
  }, [reload, intervalMs]);

  return { data, error, reload };
}
