// DroidFoundry MCP Server
// Exposes Android automation capabilities to AI agents via the Model Context Protocol.
//
// Transport: stdio (primary) — the standard for local CLI agent clients.
// The server communicates with the Rust Core via JSON-line IPC (named pipe on
// Windows / UDS on Unix). When the Core is not running, tools that require
// device access return a structured tool_unavailable error.

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";

// ---------------------------------------------------------------------------
// Core IPC client
// ---------------------------------------------------------------------------

/**
 * Minimal JSON-line IPC client for the DroidFoundry Rust Core.
 *
 * On Windows the Core exposes a named pipe: \\\\.\\pipe\\droidfoundry-core-<pid>
 * The MCP server connects to it and sends method calls.
 */
class CoreClient {
  private pipePath: string | null = null;

  /**
   * Attempt to connect to the Core pipe.
   * Returns true if connected, false if the Core is not running.
   */
  async connect(): Promise<boolean> {
    // For now, detect Core availability by checking if the pipe exists.
    // The pipe name includes the Core's PID; we look for any droidfoundry pipe.
    // In production, the Core writes a PID file that the MCP server reads.
    this.pipePath = null;
    return false;
  }

  /**
   * Call a Core method. Throws CoreNotRunningError if the Core is unavailable.
   */
  async call<T>(method: string, params?: Record<string, unknown>): Promise<T> {
    if (!this.pipePath) {
      throw new CoreNotRunningError(method);
    }
    // IPC implementation (named pipe / UDS) goes here
    throw new CoreNotRunningError(method);
  }
}

class CoreNotRunningError extends Error {
  constructor(method: string) {
    super(`DroidFoundry Core is not running. Cannot execute '${method}'.`);
    this.name = "CoreNotRunningError";
  }
}

const coreClient = new CoreClient();

// ---------------------------------------------------------------------------
// Error response helper
// ---------------------------------------------------------------------------

function toolError(code: string, message: string, retryable = false) {
  return {
    content: [{ type: "text" as const, text: JSON.stringify({ error: { code, message, retryable } }) }],
    isError: true,
  };
}

// ---------------------------------------------------------------------------
// Tool implementations
// ---------------------------------------------------------------------------

const server = new McpServer({
  name: "droidfoundry",
  version: "0.1.0",
});

// --- Environment tools -----------------------------------------------------

server.tool(
  "environment_get_status",
  "Get the current environment status: SDK path, ADB version, connected devices, and tool availability.",
  {},
  async () => {
    try {
      return {
        content: [
          {
            type: "text" as const,
            text: JSON.stringify({
              status: "ok",
              message: "Environment status requires the DroidFoundry Core to be running.",
            }),
          },
        ],
      };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message);
    }
  }
);

// --- Device tools ----------------------------------------------------------

server.tool(
  "device_list",
  "List all connected Android devices (emulators and physical).",
  {
    includeOffline: z.boolean().optional().describe("Include offline devices (default: false)"),
  },
  async ({ includeOffline }) => {
    try {
      const result = await coreClient.call<{ devices: unknown[] }>("device.list", {
        includeOffline,
      });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "device_get_info",
  "Get detailed information about a specific device by its ADB serial.",
  {
    serial: z.string().describe("ADB serial, e.g. 'emulator-5554'"),
  },
  async ({ serial }) => {
    try {
      const result = await coreClient.call("device.get_info", { serial });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "device_select",
  "Set the active device for subsequent operations.",
  {
    serial: z.string().describe("ADB serial to select"),
  },
  async ({ serial }) => {
    try {
      const result = await coreClient.call("device.select", { serial });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

// --- Emulator tools --------------------------------------------------------

server.tool(
  "emulator_list",
  "List all available Android Virtual Devices (AVDs).",
  {},
  async () => {
    try {
      const result = await coreClient.call("emulator.list");
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "emulator_start",
  "Start an emulator for the given AVD. Returns a job ID for progress tracking.",
  {
    avdName: z.string().describe("AVD name, e.g. 'Pixel_8_API_34'"),
    headless: z.boolean().optional().describe("Start without window (default: true)"),
  },
  async ({ avdName, headless }) => {
    try {
      const result = await coreClient.call("emulator.start", { avdName, headless });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "emulator_stop",
  "Stop a running emulator by its ADB serial.",
  {
    serial: z.string().describe("ADB serial of the emulator to stop"),
  },
  async ({ serial }) => {
    try {
      const result = await coreClient.call("emulator.stop", { serial });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "emulator_wait_until_ready",
  "Block until an emulator is fully booted (sys.boot_completed=1).",
  {
    serial: z.string().describe("ADB serial of the emulator"),
    timeoutSec: z.number().optional().describe("Timeout in seconds (default: 300)"),
  },
  async ({ serial, timeoutSec }) => {
    try {
      const result = await coreClient.call("emulator.wait_until_ready", {
        serial,
        timeoutSec: timeoutSec ?? 300,
      });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

// --- Application tools -----------------------------------------------------

server.tool(
  "app_install",
  "Install an APK on a device. Returns a job ID.",
  {
    serial: z.string().describe("ADB serial of the target device"),
    apkPath: z.string().describe("Absolute path to the APK file"),
  },
  async ({ serial, apkPath }) => {
    try {
      const result = await coreClient.call("app.install", { serial, apkPath });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "app_launch",
  "Launch an application by package name on a device.",
  {
    serial: z.string().describe("ADB serial of the target device"),
    packageName: z.string().describe("Android package name, e.g. 'com.example.app'"),
    activity: z.string().optional().describe("Specific activity (optional)"),
  },
  async ({ serial, packageName, activity }) => {
    try {
      const result = await coreClient.call("app.launch", { serial, packageName, activity });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "app_list",
  "List all installed packages on a device.",
  {
    serial: z.string().describe("ADB serial of the target device"),
  },
  async ({ serial }) => {
    try {
      const result = await coreClient.call("app.list", { serial });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

// --- UI tools --------------------------------------------------------------

server.tool(
  "ui_get_hierarchy",
  "Dump the UI hierarchy (accessibility tree) of the current screen.",
  {
    serial: z.string().describe("ADB serial of the target device"),
  },
  async ({ serial }) => {
    try {
      const result = await coreClient.call("ui.get_hierarchy", { serial });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "ui_take_screenshot",
  "Capture a screenshot of the device screen. Returns an artifact reference.",
  {
    serial: z.string().describe("ADB serial of the target device"),
  },
  async ({ serial }) => {
    try {
      const result = await coreClient.call("ui.take_screenshot", { serial });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "ui_tap",
  "Tap at specific coordinates or by element identifier.",
  {
    serial: z.string().describe("ADB serial of the target device"),
    x: z.number().optional().describe("X coordinate (pixel)"),
    y: z.number().optional().describe("Y coordinate (pixel)"),
    elementId: z.string().optional().describe("Resource ID of the element to tap"),
  },
  async (params) => {
    try {
      const result = await coreClient.call("ui.tap", params);
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "ui_input_text",
  "Type text into the currently focused text field.",
  {
    serial: z.string().describe("ADB serial of the target device"),
    text: z.string().describe("Text to input (Unicode-safe)"),
  },
  async ({ serial, text }) => {
    try {
      const result = await coreClient.call("ui.input_text", { serial, text });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

// --- Logcat tools ----------------------------------------------------------

server.tool(
  "logcat_read",
  "Read recent logcat output. Returns bounded lines and an artifact reference.",
  {
    serial: z.string().describe("ADB serial of the target device"),
    bufferSize: z.number().optional().describe("Number of lines to fetch (default: 100)"),
  },
  async ({ serial, bufferSize }) => {
    try {
      const result = await coreClient.call("logcat.read", {
        serial,
        bufferSize: bufferSize ?? 100,
      });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

// --- Job tools -------------------------------------------------------------

server.tool(
  "job_get",
  "Get the status and details of a job by ID.",
  {
    jobId: z.string().describe("Job ID"),
  },
  async ({ jobId }) => {
    try {
      const result = await coreClient.call("job.get", { jobId });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "job_list",
  "List recent jobs, optionally filtered by state.",
  {
    status: z
      .enum(["queued", "running", "completed", "failed", "cancelled", "timed_out"])
      .optional(),
    limit: z.number().optional().describe("Max results (default: 20)"),
  },
  async ({ status, limit }) => {
    try {
      const result = await coreClient.call("job.list", { status, limit: limit ?? 20 });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "job_cancel",
  "Cancel a running or queued job.",
  {
    jobId: z.string().describe("Job ID to cancel"),
  },
  async ({ jobId }) => {
    try {
      const result = await coreClient.call("job.cancel", { jobId });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

// --- Approval tools ----------------------------------------------------------

server.tool(
  "approval_list_pending",
  "List pending approval requests for destructive operations.",
  {},
  async () => {
    try {
      const result = await coreClient.call("approval.list_pending");
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

server.tool(
  "approval_respond",
  "Approve or reject a pending destructive operation.",
  {
    approvalId: z.string().describe("Approval token ID"),
    approved: z.boolean().describe("true to approve, false to reject"),
  },
  async ({ approvalId, approved }) => {
    try {
      const result = await coreClient.call("approval.respond", { approvalId, approved });
      return { content: [{ type: "text" as const, text: JSON.stringify(result) }] };
    } catch (e) {
      return toolError("core_not_running", (e as Error).message, true);
    }
  }
);

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

async function main() {
  await coreClient.connect();
  const transport = new StdioServerTransport();
  await server.connect(transport);
  console.error("[droidfoundry-mcp] Server started (stdio transport)");
}

main().catch((err) => {
  console.error("Fatal MCP server error:", err);
  process.exit(1);
});
