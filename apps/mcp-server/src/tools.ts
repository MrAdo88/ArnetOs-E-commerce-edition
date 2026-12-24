import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { z } from "zod";
import { ArnetBridge, ArnetUserError } from "./arnet-bridge.js";
import type { AuthContext } from "./oauth.js";

function okJson(data: unknown) {
  return {
    content: [{ type: "text" as const, text: JSON.stringify(data, null, 2) }],
    isError: false,
  };
}

function errText(message: string) {
  return {
    content: [{ type: "text" as const, text: message }],
    isError: true,
  };
}

function safeExecute<T>(fn: () => T) {
  try {
    return okJson(fn());
  } catch (err) {
    if (err instanceof ArnetUserError) {
      return errText(err.message);
    }
    // Never leak internal stack traces or raw file/SQL errors to remote MCP clients
    return errText("Er ging iets mis bij het uitvoeren van de ArnetOS-actie. Controleer de lokale ArnetOS-serverlogs.");
  }
}

export function createArnetMcpServer(bridge: ArnetBridge, getAuth: () => AuthContext | undefined): McpServer {
  const server = new McpServer(
    {
      name: "arnetos-remote-mcp",
      version: "1.0.0",
    },
    {
      capabilities: {
        tools: { listChanged: false },
      },
      instructions:
        "ArnetOS Remote MCP: inspecteer systeemstatus, agents, workflows, logs en bedrijfsdata, en start of annuleer ArnetOS-werkstromen binnen de bestaande rechten en noodstopregels. Acties met geld of externe publicaties vereisen altijd goedkeuring in ArnetOS zelf.",
    }
  );

  const actorLabel = (): string => {
    const auth = getAuth();
    return auth ? `Remote MCP (${auth.clientName})` : "Remote MCP";
  };

  // 1. System status (read-only)
  server.registerTool(
    "arnet_system_status",
    {
      title: "ArnetOS Systeemstatus",
      description:
        "Haalt de actuele status van ArnetOS op: noodstop, runtime-hartslag, aantal actieve agents, openstaande werkstromen per status en wachtende goedkeuringen.",
      inputSchema: {},
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async () =>
      safeExecute(() => {
        bridge.appendLog(actorLabel(), "MCP: arnet_system_status", "Systeemstatus opgevraagd");
        return bridge.getSystemStatus();
      })
  );

  // 2. List agents (read-only)
  server.registerTool(
    "arnet_list_agents",
    {
      title: "ArnetOS Agents Oplijsten",
      description:
        "Toont alle actieve en gepauzeerde ArnetOS-agents met hun ID, naam, rol, status en actuele werklast (open werkstromen en wachtende goedkeuringen).",
      inputSchema: {},
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async () =>
      safeExecute(() => {
        bridge.appendLog(actorLabel(), "MCP: arnet_list_agents", "Agents opgevraagd");
        return { agents: bridge.listAgents() };
      })
  );

  // 3. List workflows (templates + runs, read-only)
  server.registerTool(
    "arnet_list_workflows",
    {
      title: "ArnetOS Werkstromen Oplijsten",
      description:
        "Lijst beschikbare ArnetOS Workflow Library sjablonen (ingebouwd en eigen) en/of recente werkstroom-uitvoeringen (runs) op.",
      inputSchema: {
        kind: z
          .enum(["all", "templates", "runs"])
          .optional()
          .describe("Wat op te halen: 'templates' (sjablonen), 'runs' (uitvoeringen) of 'all' (beide, standaard)."),
        category: z
          .string()
          .max(60)
          .optional()
          .describe("Optioneel filter voor sjablooncategorie (bijv. ecommerce, dropshipping, ondernemers, eigen)."),
        state: z
          .enum(["QUEUED", "RUNNING", "BLOCKED", "VERIFYING", "APPROVAL_REQUIRED", "COMPLETED", "FAILED", "CANCELLED"])
          .optional()
          .describe("Optioneel statusfilter voor werkstroom-uitvoeringen."),
        limit: z
          .number()
          .int()
          .min(1)
          .max(50)
          .optional()
          .describe("Maximum aantal uitvoeringen om terug te geven (standaard 20, max 50)."),
      },
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async (args) =>
      safeExecute(() => {
        const kind = args.kind || "all";
        const limit = args.limit ?? 20;
        const payload: Record<string, unknown> = { kind };
        if (kind === "all" || kind === "templates") {
          payload.templates = bridge.listWorkflowTemplates(args.category).map((t) => ({
            id: t.id,
            name: t.name,
            category: t.category,
            description: t.description,
            builtin: t.builtin,
            coordinator: t.coordinator,
            step_count: t.step_count,
            required_fields: t.fields,
          }));
        }
        if (kind === "all" || kind === "runs") {
          payload.runs = bridge.listWorkflowRuns(limit, args.state);
        }
        bridge.appendLog(actorLabel(), "MCP: arnet_list_workflows", `kind=${kind}`);
        return payload;
      })
  );

  // 4. Start workflow template
  server.registerTool(
    "arnet_start_workflow",
    {
      title: "ArnetOS Werkstroom Starten",
      description:
        "Start een werkstroom uit de ArnetOS Workflow Library in de takenmotor. Vereist eventuele [veld]-waarden als platte JSON-string (bijv. {\"product\":\"Sneakers\"}). Werkt binnen agentrechten en blokkeert bij actieve noodstop.",
      inputSchema: {
        workflow_id: z
          .string()
          .min(1)
          .max(120)
          .describe("ID van de werkstroom uit arnet_list_workflows (bijv. 'ingebouwd:weekrapport' of 'product-lanceren')."),
        field_values_json: z
          .string()
          .max(4000)
          .optional()
          .describe("Optionele JSON-object string met waarden voor verplichte velden, bijv. '{\"product\":\"Koffiemolen\"}'."),
      },
      annotations: {
        readOnlyHint: false,
        destructiveHint: false,
        idempotentHint: false,
        openWorldHint: false,
      },
    },
    async (args) =>
      safeExecute(() => {
        let values: Record<string, string> = {};
        if (args.field_values_json && args.field_values_json.trim()) {
          let parsed: unknown;
          try {
            parsed = JSON.parse(args.field_values_json);
          } catch {
            throw new ArnetUserError("field_values_json is geen geldige JSON-object string.");
          }
          if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
            throw new ArnetUserError("field_values_json moet een plat JSON-object zijn (sleutel -> tekstwaarde).");
          }
          for (const [k, v] of Object.entries(parsed as Record<string, unknown>)) {
            if (typeof v !== "string" && typeof v !== "number" && typeof v !== "boolean") {
              throw new ArnetUserError(`Veld '${k}' in field_values_json moet een tekstwaarde zijn.`);
            }
            values[k] = String(v);
          }
        }
        return bridge.startWorkflowTemplate({
          workflowId: args.workflow_id.trim(),
          values,
          actor: actorLabel(),
        });
      })
  );

  // 5. Assign direct task to agent
  server.registerTool(
    "arnet_assign_task",
    {
      title: "Opdracht Geven aan ArnetOS Agent",
      description:
        "Plaatst een nieuwe opdracht in de ArnetOS-takenmotor voor een specifieke agent. De agent werkt met zijn eigen rechten, budgetlimieten en goedkeuringen.",
      inputSchema: {
        agent_id: z.string().min(1).max(60).describe("ID van de agent (zie arnet_list_agents, bijv. 'ceo', 'marketing', 'finance')."),
        title: z.string().min(1).max(200).describe("Korte, duidelijke titel van de opdracht."),
        description: z.string().min(1).max(2000).describe("Volledige instructie voor de agent."),
        acceptance_criteria: z
          .string()
          .max(2000)
          .optional()
          .describe("Optionele controlecriteria waaraan het eindresultaat moet voldoen."),
        priority: z
          .number()
          .int()
          .min(1)
          .max(3)
          .optional()
          .describe("Prioriteit: 1 (hoog), 2 (normaal, standaard) of 3 (laag)."),
      },
      annotations: {
        readOnlyHint: false,
        destructiveHint: false,
        idempotentHint: false,
        openWorldHint: false,
      },
    },
    async (args) =>
      safeExecute(() =>
        bridge.assignTask({
          agentId: args.agent_id.trim(),
          title: args.title,
          description: args.description,
          acceptanceCriteria: args.acceptance_criteria,
          priority: args.priority,
          actor: actorLabel(),
        })
      )
  );

  // 6. Get workflow status & steps (read-only)
  server.registerTool(
    "arnet_get_workflow_status",
    {
      title: "Werkstroomstatus Opvragen",
      description:
        "Haalt de gedetailleerde voortgang van een specifieke werkstroom op: status, deelstappen, recentste stapstatussen en resultaatvoorbeeld.",
      inputSchema: {
        work_item_id: z.number().int().min(1).describe("Het numerieke ID van de werkstroom."),
      },
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async (args) =>
      safeExecute(() => {
        bridge.appendLog(actorLabel(), "MCP: arnet_get_workflow_status", `#${args.work_item_id}`);
        return bridge.getWorkflowStatus(args.work_item_id);
      })
  );

  // 7. Cancel workflow (destructive)
  server.registerTool(
    "arnet_cancel_workflow",
    {
      title: "Werkstroom Annuleren",
      description:
        "Annuleert een lopende hoofdopdracht (en alle bijbehorende deelstappen) die via MCP/AI-koppeling is gestart. Opdrachten van de gebruiker zelf kunnen niet via MCP worden gestopt.",
      inputSchema: {
        work_item_id: z.number().int().min(1).describe("Het numerieke ID van de hoofdopdracht die gestopt moet worden."),
      },
      annotations: {
        readOnlyHint: false,
        destructiveHint: true,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async (args) => safeExecute(() => bridge.cancelWorkflow(args.work_item_id, actorLabel()))
  );

  // 8b. Sales & revenue overview (read-only)
  server.registerTool(
    "arnet_get_sales",
    {
      title: "ArnetOS Verkoop- en Omzetoverzicht",
      description:
        "Haalt echte verkoop-, bestel-, product- en administratiecijfers op uit ArnetOS (Shopify, overige verkoopkanalen, facturen en transacties). Meldt eerlijk als er nog geen verkoopgegevens zijn.",
      inputSchema: {},
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async () =>
      safeExecute(() => {
        bridge.appendLog(actorLabel(), "MCP: arnet_get_sales", "Verkoopoverzicht opgevraagd");
        return bridge.getSalesOverview();
      })
  );

  // 8. Logs & Approvals (read-only)
  server.registerTool(
    "arnet_get_logs_and_approvals",
    {
      title: "Actielogboek en Goedkeuringen Lezen",
      description:
        "Leest recente regels uit het ArnetOS-actielogboek en/of openstaande goedkeuringsverzoeken (alleen-lezen; goedkeuren gebeurt altijd in ArnetOS zelf).",
      inputSchema: {
        include_logs: z.boolean().optional().describe("Actielogboek meeleveren (standaard true)."),
        include_approvals: z.boolean().optional().describe("Openstaande goedkeuringen meeleveren (standaard true)."),
        limit: z.number().int().min(1).max(100).optional().describe("Maximum aantal items per lijst (standaard 25, max 100)."),
      },
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async (args) =>
      safeExecute(() => {
        const includeLogs = args.include_logs ?? true;
        const includeApprovals = args.include_approvals ?? true;
        const limit = args.limit ?? 25;
        bridge.appendLog(actorLabel(), "MCP: arnet_get_logs_and_approvals", `limit=${limit}`);
        return bridge.getLogsAndApprovals({ includeLogs, includeApprovals, limit });
      })
  );

  // 9. Search project/business data (read-only)
  server.registerTool(
    "arnet_search_data",
    {
      title: "ArnetOS Gegevens Doorzoeken",
      description:
        "Doorzoekt ArnetOS-kennisbank (Learning Studio), workflows, taken en bedrijfsdata (relaties en producten) op een zoekterm.",
      inputSchema: {
        query: z.string().min(1).max(200).describe("Zoekterm."),
        scope: z
          .enum(["all", "knowledge", "workflows", "tasks", "business"])
          .optional()
          .describe("Waar te zoeken: 'all' (standaard), 'knowledge', 'workflows', 'tasks' of 'business'."),
        limit: z.number().int().min(1).max(25).optional().describe("Maximum aantal treffers per categorie (standaard 10, max 25)."),
      },
      annotations: {
        readOnlyHint: true,
        destructiveHint: false,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async (args) =>
      safeExecute(() => {
        const scope = args.scope || "all";
        const limit = args.limit ?? 10;
        bridge.appendLog(actorLabel(), "MCP: arnet_search_data", `scope=${scope}`);
        return bridge.searchData({ query: args.query, scope, limit });
      })
  );

  // 10. Emergency stop (destructive)
  server.registerTool(
    "arnet_emergency_stop",
    {
      title: "ArnetOS Noodstop Activeren",
      description:
        "Activeert direct de ArnetOS-noodstop zodat alle agents onmiddellijk stoppen. Uitschakelen kan uitsluitend door de gebruiker in ArnetOS zelf.",
      inputSchema: {
        reason: z.string().min(1).max(300).describe("Reden waarom de noodstop wordt geactiveerd."),
      },
      annotations: {
        readOnlyHint: false,
        destructiveHint: true,
        idempotentHint: true,
        openWorldHint: false,
      },
    },
    async (args) =>
      safeExecute(() => {
        const state = bridge.activateEmergencyStop(actorLabel(), args.reason);
        return {
          emergency_stop: state,
          message: "Noodstop staat nu aan: alle ArnetOS-agents stoppen direct. Alleen de gebruiker kan de noodstop in ArnetOS opheffen.",
        };
      })
  );

  return server;
}
