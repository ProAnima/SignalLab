import empty from "../../experiments/templates/empty.json";
import http from "../../experiments/templates/http-check.json";
import branch from "../../experiments/templates/status-branch.json";
import parallel from "../../experiments/templates/parallel-flows.json";
import pingReply from "../../experiments/templates/osc-ping-reply.json";
import pollUntilReady from "../../experiments/templates/poll-until-ready.json";
import flakyApi from "../../experiments/templates/flaky-api.json";
import faultPhases from "../../experiments/templates/fault-phases.json";
import dependencyOutage from "../../experiments/templates/dependency-outage.json";
import websocketEcho from "../../experiments/templates/websocket-echo.json";
import ssrfCanary from "../../experiments/templates/ssrf-canary.json";
import accessMatrix from "../../experiments/templates/access-matrix.json";
import rateLimit from "../../experiments/templates/rate-limit.json";
import type { Experiment } from "./api";
import type { TKey } from "./i18n";

export const experimentTemplates: { id: string; title: TKey; description: TKey; document: Experiment }[] = [
  { id: "empty", title: "exp.templateEmpty", description: "exp.templateEmptyHint", document: empty as Experiment },
  { id: "http", title: "exp.templateHttp", description: "exp.templateHttpHint", document: http as Experiment },
  { id: "branch", title: "exp.templateBranch", description: "exp.templateBranchHint", document: branch as Experiment },
  { id: "parallel", title: "exp.templateParallel", description: "exp.templateParallelHint", document: parallel as Experiment },
  { id: "ping-reply", title: "exp.templatePingReply", description: "exp.templatePingReplyHint", document: pingReply as Experiment },
  { id: "poll", title: "exp.templatePoll", description: "exp.templatePollHint", document: pollUntilReady as Experiment },
  { id: "flaky-api", title: "exp.templateFlaky", description: "exp.templateFlakyHint", document: flakyApi as Experiment },
  { id: "fault-phases", title: "exp.templateFaults", description: "exp.templateFaultsHint", document: faultPhases as Experiment },
  { id: "dependency-outage", title: "exp.templateOutage", description: "exp.templateOutageHint", document: dependencyOutage as Experiment },
  { id: "websocket-echo", title: "exp.templateWsEcho", description: "exp.templateWsEchoHint", document: websocketEcho as Experiment },
  { id: "ssrf-canary", title: "exp.templateSsrf", description: "exp.templateSsrfHint", document: ssrfCanary as Experiment },
  { id: "access-matrix", title: "exp.templateAccess", description: "exp.templateAccessHint", document: accessMatrix as Experiment },
  { id: "rate-limit", title: "exp.templateRateLimit", description: "exp.templateRateLimitHint", document: rateLimit as Experiment },
];
