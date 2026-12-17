use std::{
    env,
    fs::File,
    io::{self, Read},
    os::fd::OwnedFd,
    sync::Arc,
};

use rmcp::{
    ErrorData, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
};
use rustix::fs::{self, Mode, OFlags};

const MAX_FILE_BYTES: usize = 64 * 1024;
const DIRECTORY: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct PathArgs {
    /// Relative path inside the sandbox data directory.
    path: String,
}

#[derive(Clone)]
struct Sandbox {
    lab: Arc<lab::Lab>,
    root: Arc<OwnedFd>,
    tool_router: ToolRouter<Self>,
}

impl Sandbox {
    fn parent<'a>(&self, path: &'a str) -> io::Result<(OwnedFd, &'a str)> {
        // Validate the entire input before accessing any component.
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        if path
            .split('/')
            .any(|part| matches!(part, "" | "." | "..") || part.contains('\0'))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "use a relative path with no empty, dot, or dot-dot components",
            ));
        }

        // Open each parent relative to the preceding descriptor without following symlinks.
        let mut directory = rustix::io::dup(&self.root)?;
        if !parent.is_empty() {
            for component in parent.split('/') {
                directory = fs::openat(&directory, component, DIRECTORY, Mode::empty())?;
            }
        }
        Ok((directory, name))
    }

    fn read_file(&self, path: &str) -> io::Result<String> {
        let (parent, name) = self.parent(path)?;
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let file = File::from(fs::openat(&parent, name, flags, Mode::empty())?);
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a regular file",
            ));
        }

        let mut bytes = Vec::new();
        file.take((MAX_FILE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_FILE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "file exceeds 64 KiB",
            ));
        }
        String::from_utf8(bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file is not valid UTF-8"))
    }

    fn make_directory(&self, path: &str) -> io::Result<String> {
        let (parent, name) = self.parent(path)?;
        fs::mkdirat(&parent, name, Mode::RWXU)?;
        Ok(format!("Created directory {path}"))
    }
}

fn tool_result(result: io::Result<String>) -> CallToolResult {
    match result {
        Ok(message) => CallToolResult::success(vec![ContentBlock::text(message)]),
        Err(error) => CallToolResult::error(vec![ContentBlock::text(error.to_string())]),
    }
}

mod lab;
impl Sandbox {
    fn dispatch(&self, name: &str, args: serde_json::Value) -> Result<CallToolResult, ErrorData> {
        Ok(tool_result(
            self.lab.call(name, args).map(|v| v.to_string()),
        ))
    }
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct CreateAlgorithm {
    filename: String,
    language: String,
    source: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct CreateTest {
    algorithm_id: String,
    input_filename: String,
    input_data: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct ListTests {
    algorithm_id: Option<String>,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct RunTests {
    test_id: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct DeleteAlgorithm {
    algorithm_id: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct DeleteTest {
    test_id: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct DeleteReport {
    report_id: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct RetrieveReport {
    report_id: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct AlgorithmCpu {
    report_id: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct AlgorithmRam {
    report_id: String,
}
#[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
struct AlgorithmDiskUsage {
    report_id: String,
}

#[tool_router]
impl Sandbox {
    #[tool(
        description = "Read a UTF-8 text file up to 64 KiB from the sandbox data directory",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn cat(
        &self,
        Parameters(args): Parameters<PathArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        Ok(tool_result(self.read_file(&args.path)))
    }

    #[tool(
        description = "Create one directory under an existing parent in the sandbox data directory",
        annotations(destructive_hint = false, open_world_hint = false)
    )]
    async fn mkdir(
        &self,
        Parameters(args): Parameters<PathArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        Ok(tool_result(self.make_directory(&args.path)))
    }
    #[tool(
        description = "Save a single java, python, c or rust source file.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn create_algorithm(
        &self,
        Parameters(a): Parameters<CreateAlgorithm>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("create_algorithm", serde_json::json!(a))
    }
    #[tool(
        description = "Create a benchmark test for an existing algorithm file and save the input data supplied by the AI. The test runs the algorithm file directly with the input file path as an argument. It produces a resource and runtime report without generating a separate tester program.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn create_test(
        &self,
        Parameters(a): Parameters<CreateTest>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("create_test", serde_json::json!(a))
    }
    #[tool(
        description = "List tests, optionally by algorithm.",
        annotations(read_only_hint = true, destructive_hint = false)
    )]
    async fn list_tests(
        &self,
        Parameters(a): Parameters<ListTests>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("list_tests", serde_json::json!(a))
    }
    #[tool(
        description = "List saved algorithms.",
        annotations(read_only_hint = true, destructive_hint = false)
    )]
    async fn list_algorithms(&self) -> Result<CallToolResult, ErrorData> {
        self.dispatch("list_algorithms", serde_json::json!({}))
    }
    #[tool(
        description = "List report IDs and statuses.",
        annotations(read_only_hint = true, destructive_hint = false)
    )]
    async fn list_reports(&self) -> Result<CallToolResult, ErrorData> {
        self.dispatch("list_reports", serde_json::json!({}))
    }
    #[tool(
        description = "Inspect effective settings in bytes, seconds and counts.",
        annotations(read_only_hint = true, destructive_hint = false)
    )]
    async fn get_lab_settings(&self) -> Result<CallToolResult, ErrorData> {
        self.dispatch("get_lab_settings", serde_json::json!({}))
    }
    #[tool(
        description = "Run once and return a UTC report ID immediately, or busy.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn run_tests(
        &self,
        Parameters(a): Parameters<RunTests>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("run_tests", serde_json::json!(a))
    }
    #[tool(
        description = "Delete an algorithm and its tests. Preserve reports.",
        annotations(read_only_hint = false, destructive_hint = true)
    )]
    async fn delete_algorithm(
        &self,
        Parameters(a): Parameters<DeleteAlgorithm>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("delete_algorithm", serde_json::json!(a))
    }
    #[tool(
        description = "Delete one test. Preserve reports.",
        annotations(read_only_hint = false, destructive_hint = true)
    )]
    async fn delete_test(
        &self,
        Parameters(a): Parameters<DeleteTest>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("delete_test", serde_json::json!(a))
    }
    #[tool(
        description = "Delete one saved report.",
        annotations(read_only_hint = false, destructive_hint = true)
    )]
    async fn delete_report(
        &self,
        Parameters(a): Parameters<DeleteReport>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("delete_report", serde_json::json!(a))
    }
    #[tool(
        description = "Read a finished report or check its status.",
        annotations(read_only_hint = true, destructive_hint = false)
    )]
    async fn retrieve_report(
        &self,
        Parameters(a): Parameters<RetrieveReport>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("retrieve_report", serde_json::json!(a))
    }
    #[tool(
        description = "Read CPU metrics.",
        annotations(read_only_hint = true, destructive_hint = false)
    )]
    async fn algorithm_cpu(
        &self,
        Parameters(a): Parameters<AlgorithmCpu>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("algorithm_cpu", serde_json::json!(a))
    }
    #[tool(
        description = "Read memory metrics.",
        annotations(read_only_hint = true, destructive_hint = false)
    )]
    async fn algorithm_ram(
        &self,
        Parameters(a): Parameters<AlgorithmRam>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("algorithm_ram", serde_json::json!(a))
    }
    #[tool(
        description = "Read disk metrics.",
        annotations(read_only_hint = true, destructive_hint = false)
    )]
    async fn algorithm_disk_usage(
        &self,
        Parameters(a): Parameters<AlgorithmDiskUsage>,
    ) -> Result<CallToolResult, ErrorData> {
        self.dispatch("algorithm_disk_usage", serde_json::json!(a))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Sandbox {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }
}

use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A Rust-owned file descriptor closes on exec, so a worker can't hold the session open.
    let dir = std::path::PathBuf::from(env::var("LAB_DIR")?);
    if dir != std::path::Path::new("/run/algorithm-lab") {
        return Err("unexpected session directory".into());
    }
    let lock = File::create(dir.join("lock"))?;
    lock.try_lock().map_err(|_| "Lab already running")?;
    let reset = std::process::Command::new("sudo")
        .args(["-n", "python3", "runner.py", "reset"])
        .status()?;
    if !reset.success() {
        return Err("sandbox reset failed".into());
    }
    for name in ["data", "algorithms", "tests", "reports"] {
        let target = dir.join(name);
        if target.try_exists()? {
            std::fs::remove_dir_all(target)?;
        }
    }
    std::fs::create_dir(dir.join("data"))?;
    std::fs::write(dir.join("pid"), std::process::id().to_string())?;
    let path = env::var_os("MCP_DATA_ROOT").ok_or("MCP_DATA_ROOT must be set")?;
    if !std::path::Path::new(&path).is_absolute() {
        return Err("MCP_DATA_ROOT must be an absolute path".into());
    }
    let server = Sandbox {
        lab: Arc::new(lab::Lab::open()?),
        root: Arc::new(fs::open(path.as_os_str(), DIRECTORY, Mode::empty())?),
        tool_router: Sandbox::tool_router(),
    };
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default().with_json_response(true),
    );
    let app = axum::Router::new().nest_service("/mcp", service);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    eprintln!("Algorithm Lab listening on sandbox port 8080");
    axum::serve(listener, app).await?;
    Ok(())
}
