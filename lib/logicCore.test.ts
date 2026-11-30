import { describe, expect, it } from "vitest";
import { LogicContext, LogicGraph, executeLogicGraph } from "./logicEngine";
import { planLogicGraph } from "./logicCore";
import { planLogic } from "./wasmLogic";

const graph: LogicGraph = {
  version: 1,
  variables: [{ id: "v1", name: "cartCount", type: "number", initialValue: 0 }],
  nodes: [
    { id: "tap", type: "onTap", x: 0, y: 0, state: { widgetId: "btn" } },
    { id: "set", type: "setVariable", x: 1, y: 0, state: { variableId: "v1", action: "increment", value: "1" } },
    { id: "nav", type: "navigate", x: 2, y: 0, state: { target: "home", transition: "fade" } },
    { id: "fb", type: "showFeedback", x: 3, y: 0, state: { message: "Added", kind: "snackbar" } },
  ],
  connections: [
    { id: "a", from: "tap", fromPort: "next", to: "set", toPort: "event" },
    { id: "b", from: "set", fromPort: "next", to: "nav", toPort: "event" },
    { id: "c", from: "nav", fromPort: "next", to: "fb", toPort: "event" },
  ],
};

const context = () => {
  const calls: string[] = [];
  const vars: Record<string, string | number | boolean> = { v1: 0 };
  const ctx: LogicContext = {
    variables: vars,
    setVariable: (id, value) => { vars[id] = value; calls.push(`set:${id}=${value}`); },
    navigate: (target, transition) => calls.push(`nav:${target}:${transition}`),
    snackbar: (message) => calls.push(`snack:${message}`),
    dialog: (message) => calls.push(`dialog:${message}`),
    controlMedia: (id, command) => calls.push(`media:${id}:${command}`),
    mutateWidget: (id, action) => calls.push(`widget:${id}:${action}`),
    wait: async (ms) => { calls.push(`wait:${ms}`); },
  };
  return { ctx, calls, vars };
};

describe("event logic planner", () => {
  it("produces the same steps through the reference and adapter", () => {
    const event = { type: "tap" as const, widgetId: "btn" };
    const expected = planLogicGraph(graph, event, { v1: 0 });
    expect(planLogic(graph, event, { v1: 0 })).toEqual(expected);
    expect(expected.map((s) => s.nodeId)).toEqual(["tap", "set", "nav", "fb"]);
    expect(expected.map((s) => s.detail)).toEqual(["onTap → next", "cartCount = 1", "navigate home", "feedback: Added"]);
    expect(expected[1].action).toEqual({ kind: "setVariable", id: "v1", value: 1 });
    expect(expected[2].action).toEqual({ kind: "navigate", target: "home", transition: "fade" });
    expect(expected[3].action).toEqual({ kind: "feedback", message: "Added", dialog: false });
  });

  it("only fires a trigger bound to the widget that was tapped", () => {
    expect(planLogicGraph(graph, { type: "tap", widgetId: "other" }, {})).toEqual([]);
  });

  it("routes a condition and applies the planned actions in order", async () => {
    const conditional: LogicGraph = {
      version: 1,
      variables: [{ id: "v", name: "ready", type: "boolean", initialValue: true }],
      nodes: [
        { id: "load", type: "onScreenLoad", x: 0, y: 0, state: { frameId: "home" } },
        { id: "if", type: "ifCondition", x: 1, y: 0, state: { variableId: "v", op: "==", compare: "true" } },
        { id: "wait", type: "delay", x: 2, y: 0, state: { durationMs: 300 } },
        { id: "ok", type: "showFeedback", x: 3, y: 0, state: { message: "Ready", kind: "dialog" } },
      ],
      connections: [
        { id: "a", from: "load", fromPort: "next", to: "if", toPort: "event" },
        { id: "b", from: "if", fromPort: "true", to: "wait", toPort: "event" },
        { id: "c", from: "wait", fromPort: "next", to: "ok", toPort: "event" },
      ],
    };
    const { ctx, calls } = context();
    ctx.variables.v = true;
    const steps = await executeLogicGraph(conditional, { type: "screenLoad", frameId: "home" }, ctx);
    expect(steps.map((s) => s.type)).toEqual(["onScreenLoad", "ifCondition", "delay", "showFeedback"]);
    expect(calls).toEqual(["wait:300", "dialog:Ready"]);
  });
});
