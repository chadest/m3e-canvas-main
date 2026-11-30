/* The pure part of the event logic runtime: given a graph, an event and the current variables,
 * compute the ordered steps and the UI actions they ask for. No side effects are performed here —
 * TypeScript (or the Rust core) plans, and lib/logicEngine applies the actions. */

import { LogicEvent, LogicGraph, LogicNodeType, StateValue } from "./logicEngine";

export type PlanAction =
  | { kind: "none" }
  | { kind: "setVariable"; id: string; value: StateValue }
  | { kind: "wait"; ms: number }
  | { kind: "navigate"; target: string; transition: string }
  | { kind: "feedback"; message: string; dialog: boolean }
  | { kind: "controlMedia"; widgetId: string; command: string }
  | { kind: "mutateWidget"; widgetId: string; action: string; value?: StateValue };

export type PlanStep = { nodeId: string; type: LogicNodeType; detail: string; action: PlanAction };

const TRIGGER_EVENT: Record<string, string> = {
  onTap: "tap", onScreenLoad: "screenLoad", onValueChange: "valueChange", onMediaComplete: "mediaComplete",
};

const variableName = (graph: LogicGraph, id: string) => graph.variables.find((v) => v.id === id)?.name ?? id;
/** variables are keyed by id in the live preview; the name is only for the debugger text */
const readVariable = (variables: Record<string, StateValue>, graph: LogicGraph, id: string): StateValue | undefined =>
  variables[id] ?? variables[variableName(graph, id)];

const coerce = (value: StateValue | undefined, type: "boolean" | "number" | "string"): StateValue => {
  if (type === "boolean") return typeof value === "boolean" ? value : String(value) === "true";
  if (type === "number") return typeof value === "number" ? value : Number(value) || 0;
  return value === undefined ? "" : String(value);
};

function compare(left: StateValue, op: string, right: StateValue): boolean {
  const a = String(left);
  const b = String(right);
  switch (op) {
    case "!=": return a !== b;
    case ">": return Number(a) > Number(b);
    case "<": return Number(a) < Number(b);
    case "contains": return a.includes(b);
    case "isEmpty": return a.trim().length === 0;
    default: return a === b;
  }
}

/** Mirrors the original executeLogicGraph walk, but returns actions instead of running them. */
export function planLogicGraph(
  graph: LogicGraph,
  event: LogicEvent,
  vars: Record<string, StateValue>,
): PlanStep[] {
  const steps: PlanStep[] = [];
  const variables = { ...vars };
  const starts = graph.nodes.filter((node) => {
    if (TRIGGER_EVENT[node.type] !== event.type) return false;
    const target = String(node.state.widgetId ?? node.state.frameId ?? "");
    return !target || target === event.widgetId || target === event.frameId;
  });
  const visited = new Set<string>();
  const queue: { nodeId: string; port: string; value?: StateValue }[] = starts.map((node) => ({ nodeId: node.id, port: "next", value: event.value }));

  while (queue.length) {
    const { nodeId, port, value } = queue.shift()!;
    const node = graph.nodes.find((n) => n.id === nodeId);
    if (!node || visited.has(`${node.id}:${port}`)) continue;
    visited.add(`${node.id}:${port}`);
    let outgoing = port === "value" ? "value" : "next";
    let detail = "";
    let action: PlanAction = { kind: "none" };

    switch (node.type) {
      case "onTap":
      case "onScreenLoad":
      case "onMediaComplete":
        detail = `${node.type} → ${port}`;
        break;
      case "onValueChange":
        detail = `value ${String(value ?? "")}`;
        break;
      case "ifCondition": {
        const id = String(node.state.variableId ?? "");
        const variable = variableName(graph, id);
        const left = value ?? readVariable(variables, graph, id) ?? "";
        const result = compare(left, String(node.state.op ?? "=="), String(node.state.compare ?? ""));
        outgoing = result ? "true" : "false";
        detail = `${variable} ${String(node.state.op ?? "==")} ${String(node.state.compare ?? "")} → ${outgoing}`;
        break;
      }
      case "setVariable": {
        const id = String(node.state.variableId ?? "");
        const variable = graph.variables.find((v) => v.id === id);
        let next: StateValue = String(node.state.value ?? "");
        const current = readVariable(variables, graph, id);
        if (node.state.action === "toggle") next = !Boolean(current);
        else if (node.state.action === "increment") next = Number(current ?? 0) + 1;
        else if (node.state.action === "decrement") next = Number(current ?? 0) - 1;
        else if (variable) next = coerce(next, variable.type);
        variables[id] = next;
        action = { kind: "setVariable", id, value: next };
        detail = `${variableName(graph, id)} = ${String(next)}`;
        break;
      }
      case "delay": {
        const ms = Math.max(0, Number(node.state.durationMs ?? 300));
        action = { kind: "wait", ms };
        detail = `wait ${ms}ms`;
        break;
      }
      case "navigate":
        action = { kind: "navigate", target: String(node.state.target ?? ""), transition: String(node.state.transition ?? "fade") };
        detail = `navigate ${String(node.state.target ?? "")}`;
        break;
      case "showFeedback": {
        const message = String(node.state.message ?? "");
        action = { kind: "feedback", message, dialog: node.state.kind === "dialog" };
        detail = `feedback: ${message}`;
        break;
      }
      case "controlMedia":
        action = { kind: "controlMedia", widgetId: String(node.state.widgetId ?? ""), command: String(node.state.command ?? "toggle") };
        detail = `media ${String(node.state.command ?? "toggle")}`;
        break;
      case "mutateWidget":
        action = { kind: "mutateWidget", widgetId: String(node.state.widgetId ?? ""), action: String(node.state.action ?? "show"), value };
        detail = `widget ${String(node.state.action ?? "show")}`;
        break;
    }
    steps.push({ nodeId: node.id, type: node.type, detail, action });
    for (const wire of graph.connections.filter((c) => c.from === node.id && c.fromPort === outgoing))
      queue.push({ nodeId: wire.to, port: wire.toPort === "value" ? "value" : "next", value });
  }
  return steps;
}
