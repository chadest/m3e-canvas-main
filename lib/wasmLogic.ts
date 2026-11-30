/* Adapter for the event-logic planner. The Rust core computes the steps and actions; TypeScript
 * only applies them. When Rust is unavailable the reference planner answers instead. */

import { LogicEvent, LogicGraph, StateValue } from "./logicEngine";
import { PlanStep, planLogicGraph } from "./logicCore";
import { getComputeModule } from "./wasmCompute";

export function planLogic(
  graph: LogicGraph,
  event: LogicEvent,
  variables: Record<string, StateValue>,
): PlanStep[] {
  const mod = getComputeModule();
  if (mod?.plan_logic) {
    try {
      const json = mod.plan_logic(JSON.stringify(graph), JSON.stringify(event), JSON.stringify(variables));
      const steps = JSON.parse(json) as PlanStep[];
      if (Array.isArray(steps)) {
        /* Rust serialises a missing value as null; the TS contract uses undefined */
        for (const step of steps)
          if (step.action.kind === "mutateWidget" && step.action.value === null) delete step.action.value;
        return steps;
      }
    } catch {
      /* fall through to the TS reference planner */
    }
  }
  (globalThis as {
    __m3eLogicFallback?: (g: string, e: string, v: string) => string;
  }).__m3eLogicFallback = (g, e, v) =>
    JSON.stringify(planLogicGraph(JSON.parse(g) as LogicGraph, JSON.parse(e) as LogicEvent, JSON.parse(v) as Record<string, StateValue>));
  return planLogicGraph(graph, event, variables);
}
