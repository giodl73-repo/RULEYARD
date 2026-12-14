import init,{forecast_request} from "./pkg/hunt_planner.js";
await init();
const probe = JSON.parse(forecast_request(JSON.stringify({
  seed: "synthetic-readiness",
  runs: 1,
  variant: "guided-final-set",
  team: {skill: 3, parallelism: 2},
  puzzles: [5, 7, 4, 8, 6, 5].map(answer_length => ({difficulty: 3, answer_length})),
})));
if (probe.kind !== "report" || probe.candidate.summary.runs !== 1) {
  throw new Error("Rust forecast startup check failed.");
}
postMessage({type:"ready"});
self.onmessage=({data})=>{const started=performance.now();try{const report=forecast_request(data.text);postMessage({type:"result",id:data.id,report,elapsedMs:performance.now()-started});}catch(error){postMessage({type:"error",id:data.id,message:String(error)});}};
