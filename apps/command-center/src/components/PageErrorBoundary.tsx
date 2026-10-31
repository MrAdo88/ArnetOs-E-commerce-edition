import { Component, type ReactNode } from "react";

type Props = { children: ReactNode };
type State = { failed: boolean };

/**
 * Houdt een kapotte pagina geïsoleerd. Navigatie remount de boundary via key={page}.
 * Dit is voor render-/lifecyclefouten; netwerk- en eventfouten hebben eigen handlers.
 */
export class PageErrorBoundary extends Component<Props, State> {
  state: State = { failed: false };

  static getDerivedStateFromError(): State {
    return { failed: true };
  }

  render() {
    if (this.state.failed) {
      return (
        <section className="card stack" role="alert" aria-label="Paginafout">
          <h2>Deze pagina kon niet worden geladen</h2>
          <p className="muted">
            Er is een onverwachte fout opgetreden. Andere onderdelen van ARNET blijven bereikbaar.
          </p>
          <button className="btn primary" onClick={() => this.setState({ failed: false })}>
            Pagina opnieuw proberen
          </button>
        </section>
      );
    }
    return this.props.children;
  }
}
