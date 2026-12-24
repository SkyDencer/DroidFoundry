// Minimal MCP client test — speaks raw JSON-RPC 2.0 over stdio to the MCP server.
// Validates: initialize handshake, tools/list, and a tool call that must
// return a structured error (core_not_running) because the Rust Core isn't up.
import { spawn } from "node:child_process";

const server = spawn("node", ["dist/index.js"], {
  cwd: "G:/github_tools/DroidFoundry/apps/mcp-server",
  stdio: ["pipe", "pipe", "pipe"],
});

let buf = "";
const pending = new Map();
let nextId = 1;

server.stdout.on("data", (d) => {
  buf += d.toString();
  let idx;
  while ((idx = buf.indexOf("\n")) !== -1) {
    const line = buf.slice(0, idx).trim();
    buf = buf.slice(idx + 1);
    if (!line) continue;
    const msg = JSON.parse(line);
    if (msg.id && pending.has(msg.id)) {
      pending.get(msg.id)(msg);
      pending.delete(msg.id);
    } else {
      console.log("[event]", JSON.stringify(msg).slice(0, 200));
    }
  }
});
server.stderr.on("data", (d) => process.stderr.write("[mcp-server] " + d));

function rpc(method, params) {
  return new Promise((resolve) => {
    const id = nextId++;
    pending.set(id, resolve);
    server.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
    setTimeout(() => {
      if (pending.has(id)) {
        pending.delete(id);
        resolve({ error: { message: "timeout" } });
      }
    }, 10000);
  });
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

(async () => {
  await sleep(500); // let the server boot

  // 1. initialize
  const init = await rpc("initialize", {
    protocolVersion: "2024-11-05",
    capabilities: {},
    clientInfo: { name: "droidfoundry-test-client", version: "1.0.0" },
  });
  const ok1 = init.result?.serverInfo?.name === "droidfoundry";
  console.log("TEST 1 initialize:", ok1 ? "PASS" : "FAIL", JSON.stringify(init.result?.serverInfo ?? init.error));

  // 2. tools/list
  const tools = await rpc("tools/list", {});
  const toolNames = (tools.result?.tools ?? []).map((t) => t.name);
  const expected = [
    "environment_get_status","device_list","device_get_info","device_select",
    "emulator_list","emulator_start","emulator_stop","emulator_wait_until_ready",
    "app_install","app_launch","app_list",
    "ui_get_hierarchy","ui_take_screenshot","ui_tap","ui_input_text",
    "logcat_read","job_get","job_list","job_cancel","approval_list_pending","approval_respond",
  ];
  const missing = expected.filter((n) => !toolNames.includes(n));
  const ok2 = missing.length === 0 && toolNames.length === expected.length;
  console.log("TEST 2 tools/list:", ok2 ? `PASS (${toolNames.length} tools)` : `FAIL missing=${JSON.stringify(missing)}`);

  // 3. tool call: device_list must return a structured core_not_running error
  const call = await rpc("tools/call", { name: "device_list", arguments: {} });
  const text = call.result?.content?.[0]?.text ?? "";
  const parsed = JSON.parse(text);
  const ok3 = call.result?.isError === true && parsed.error?.code === "core_not_running";
  console.log("TEST 3 tool call structured error:", ok3 ? "PASS" : "FAIL", text);

  console.log(ok1 && ok2 && ok3 ? "ALL TESTS PASSED" : "SOME TESTS FAILED");
  server.kill();
  process.exit(ok1 && ok2 && ok3 ? 0 : 1);
})();
