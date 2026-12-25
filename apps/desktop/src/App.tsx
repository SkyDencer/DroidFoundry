import { useEffect, useState } from "react";
import {
  deviceList,
  envStatus,
  emulatorList,
  jobList,
  mcpStatus,
  type DeviceInfo,
  type EnvStatus,
  type AvdInfo,
  type JobSummary,
  type McpStatus,
} from "./lib/api";

type Status = "loading" | "ready" | "error";

export default function App() {
  const [status, setStatus] = useState<Status>("loading");
  const [devices, setDevices] = useState<DeviceInfo[]>([]);
  const [avds, setAvds] = useState<AvdInfo[]>([]);
  const [jobs, setJobs] = useState<JobSummary[]>([]);
  const [env, setEnv] = useState<EnvStatus | null>(null);
  const [mcp, setMcp] = useState<McpStatus | null>(null);
  const [error, setError] = useState<string>("");

  useEffect(() => {
    (async () => {
      try {
        const [devResp, avdsResp, jobsResp, envResp, mcpResp] =
          await Promise.all([
            deviceList(),
            emulatorList(),
            jobList(),
            envStatus(),
            mcpStatus(),
          ]);
        setDevices(devResp.devices);
        setAvds(avdsResp);
        setJobs(jobsResp);
        setEnv(envResp);
        setMcp(mcpResp);
        setStatus("ready");
      } catch (e) {
        setError(String(e));
        setStatus("error");
      }
    })();
  }, []);

  return (
    <div className="app">
      <header className="header">
        <h1>DroidFoundry</h1>
        <span className="subtitle">
          Android Emulator Management &amp; Automation
        </span>
      </header>

      {status === "loading" && <p className="status">Loading…</p>}
      {status === "error" && (
        <div className="card error">
          <strong>Failed to load environment</strong>
          <pre>{error}</pre>
        </div>
      )}

      {status === "ready" && (
        <div className="grid">
          <Section title="Environment" icon="📦">
            {env ? (
              <dl>
                <dt>SDK found</dt>
                <dd>{env.sdk_found ? "yes" : "no"}</dd>
                {env.adb_path && (
                  <>
                    <dt>ADB</dt>
                    <dd className="mono">{env.adb_path}</dd>
                  </>
                )}
                {env.platforms.length > 0 && (
                  <>
                    <dt>Platforms</dt>
                    <dd>{env.platforms.join(", ")}</dd>
                  </>
                )}
              </dl>
            ) : (
              <p>Unknown</p>
            )}
          </Section>

          <Section title={`Devices (${devices.length})`} icon="📱">
            {devices.length === 0 ? (
              <p className="muted">No devices connected.</p>
            ) : (
              <ul className="list">
                {devices.map((d) => (
                  <li key={d.serial}>
                    <strong>{d.serial}</strong>
                    <span className={`badge ${d.state}`}>{d.state}</span>
                    {d.avd_name && <span className="muted"> {d.avd_name}</span>}
                  </li>
                ))}
              </ul>
            )}
          </Section>

          <Section title={`Emulators (${avds.length})`} icon="🖥️">
            {avds.length === 0 ? (
              <p className="muted">No AVDs configured.</p>
            ) : (
              <ul className="list">
                {avds.map((a) => (
                  <li key={a.name}>
                    <strong>{a.name}</strong>
                    <span className="badge">{a.state}</span>
                    {a.api_level && (
                      <span className="muted"> API {a.api_level}</span>
                    )}
                  </li>
                ))}
              </ul>
            )}
          </Section>

          <Section title={`Jobs (${jobs.length})`} icon="🗂️">
            {jobs.length === 0 ? (
              <p className="muted">No jobs.</p>
            ) : (
              <ul className="list">
                {jobs.map((j) => (
                  <li key={j.id}>
                    <strong>{j.job_type}</strong>
                    <span className={`badge ${j.state}`}>{j.state}</span>
                    <span className="muted">
                      {" "}
                      {Math.round(j.progress * 100)}%
                    </span>
                  </li>
                ))}
              </ul>
            )}
          </Section>

          <Section title="MCP Server" icon="🔌">
            {mcp ? (
              <dl>
                <dt>Server</dt>
                <dd>
                  {mcp.server} v{mcp.version}
                </dd>
                <dt>Transport</dt>
                <dd>{mcp.transport}</dd>
                <dt>Core running</dt>
                <dd>{mcp.core_running ? "yes" : "no"}</dd>
              </dl>
            ) : (
              <p className="muted">Unknown</p>
            )}
          </Section>
        </div>
      )}
    </div>
  );
}

function Section({
  title,
  icon,
  children,
}: {
  title: string;
  icon: string;
  children: React.ReactNode;
}) {
  return (
    <section className="card">
      <h2>
        <span className="icon">{icon}</span> {title}
      </h2>
      {children}
    </section>
  );
}
