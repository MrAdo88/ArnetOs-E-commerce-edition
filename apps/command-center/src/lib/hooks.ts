import { useCallback, useEffect, useState } from "react";
import { errorText } from "./api";

/**
 * Laadt gegevens en ververst ze elke `intervalMs` (de agent-runtime werkt op de
 * achtergrond verder). Geeft ook een `reload` voor direct verversen na een actie.
 */
export function usePolled<T>(load: () => Promise<T>, intervalMs = 5000) {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);

  /** Ververst nu en geeft de nieuwe gegevens terug (null bij een fout). */
  const reload = useCallback(async (): Promise<T | null> => {
    try {
      const fresh = await load();
      setData(fresh);
      setError(null);
      return fresh;
    } catch (e) {
      setError(errorText(e));
      return null;
    }
  }, [load]);

  useEffect(() => {
    void reload();
    const id = setInterval(() => void reload(), intervalMs);
    return () => clearInterval(id);
  }, [reload, intervalMs]);

  return { data, error, reload };
}
