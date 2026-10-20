import { plannedAgents } from "../lib/demo";

export function Agents() {
  return (
    <div className="stack">
      <p className="lead">
        Elke agent wordt een losse module. De CEO-agent verdeelt het werk en bewaakt de prestaties van de andere
        agents. Acties met geld vragen altijd eerst jouw goedkeuring, tenzij je per agent een limiet instelt.
      </p>
      <div className="grid three">
        {plannedAgents.map((a) => (
          <div key={a.name} className="card agent-card">
            <div className="agent-head">
              <h3>{a.name}</h3>
              <span className="badge planned">Fase {a.phase}</span>
            </div>
            <p className="muted">{a.role}</p>
            <div className="card-note">Status: nog niet actief</div>
          </div>
        ))}
      </div>
    </div>
  );
}
