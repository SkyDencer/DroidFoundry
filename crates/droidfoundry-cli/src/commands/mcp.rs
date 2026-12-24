use crate::McpCommand;

pub fn run(cmd: &McpCommand, json: bool) -> std::process::ExitCode {
    match cmd {
        McpCommand::Status => {
            let status = serde_json::json!({
                "server": "droidfoundry-mcp",
                "version": "0.1.0",
                "transport": "stdio",
                "core_running": false,
            });
            if json {
                println!("{}", serde_json::to_string_pretty(&status).unwrap());
            } else {
                println!("MCP server v{} (stdio transport)", status["version"]);
            }
            std::process::ExitCode::SUCCESS
        }
        McpCommand::Config => {
            let config = serde_json::json!({
                "mcpServers": {
                    "droidfoundry": {
                        "command": "npx",
                        "args": ["droidfoundry-mcp"],
                        "env": {}
                    }
                }
            });
            println!("{}", serde_json::to_string_pretty(&config).unwrap());
            std::process::ExitCode::SUCCESS
        }
    }
}
