import {test,expect} from "@playwright/test";
import {readFile} from "node:fs/promises";

test("embedded startup recovers and a refused forecast keeps the engine ready",async({page,baseURL})=>{
 await page.setViewportSize({width:390,height:844});
 const parent=new URL("/readiness-test",baseURL);
 await page.route(parent.href,route=>route.fulfill({
  contentType:"text/html",
  body:`<script>
   window.states=[];
   addEventListener("message",event=>{
    if(event.origin===location.origin&&event.source===document.querySelector("iframe").contentWindow&&
       event.data?.type==="portfolio.workbench.status.v1"&&event.data.project==="HUNT"){
     window.states.push(event.data.state);
    }
   });
  </script><iframe title="HUNT" src="${new URL(baseURL).pathname}"></iframe>`
 }));
 const wasm="**/*.wasm";
 await page.route(wasm,route=>route.fulfill({status:503,body:"unavailable"}));
 await page.goto(parent.href);
 const frame=page.frameLocator("iframe");
 const states=()=>page.evaluate(()=>window.states);
 await expect.poll(states).toEqual(["error"]);
 await page.unroute(wasm);
 await frame.locator("#restart").press("Enter");
 await expect.poll(states).toEqual(["error","ready"]);
 await expect(frame.locator("#report")).toBeDisabled();
 const input=frame.locator("#input");
 await expect(input).not.toHaveValue("");
 const example=await input.inputValue();
 const run=frame.locator("#run");
 const download=async id=>{
  const pending=page.waitForEvent("download");
  await frame.locator("#"+id).press("Enter");
  return readFile(await (await pending).path(),"utf8");
 };
 await run.press("Enter");
 await expect(frame.locator("#report")).toBeEnabled();
 const report=await download("report");
 expect(JSON.parse(report).seed).toBe("synthetic-reader");
 expect(await download("request")).toBe(example);
 const invalid=JSON.stringify({...JSON.parse(example),runs:0});
 await input.fill(invalid);
 await expect(frame.locator("#report")).toBeDisabled();
 await run.press("Enter");
 await expect(frame.locator("#status")).toContainText("runs must be 1..128");
 await expect(input).toHaveValue(invalid);
 await expect(frame.locator("#request")).toBeDisabled();
 await input.fill(example);
 await run.press("Enter");
 await expect(frame.locator("#report")).toBeEnabled();
 expect(await download("request")).toBe(example);
 expect(await download("report")).toBe(report);
 expect(await states()).toEqual(["error","ready"]);
});
