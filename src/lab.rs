use serde_json::{Value as V, json};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
};
type Records = BTreeMap<String, V>;
#[derive(Default)]
struct State {
    issued: std::collections::BTreeSet<String>,
    algorithms: Records,
    tests: Records,
    reports: Records,
}
pub struct Lab {
    dir: PathBuf,
    settings: V,
    rust: String,
    state: Mutex<State>,
}

fn valid(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
fn new_id() -> io::Result<String> {
    Ok(fs::read_to_string("/proc/sys/kernel/random/uuid")?
        .trim()
        .to_owned())
}
fn utc() -> io::Result<String> {
    let date = Command::new("date")
        .args(["-u", "+%Y%m%d-%H%M%S"])
        .output()?;
    let s = String::from_utf8_lossy(&date.stdout).trim().to_owned();
    if !date.status.success() || s.len() != 15 {
        return Err(io::Error::other("UTC clock unavailable"));
    }
    Ok(s)
}
fn monotonic() -> f64 {
    let t = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
    t.tv_sec as f64 + t.tv_nsec as f64 / 1e9
}
impl Lab {
    pub fn open() -> io::Result<Self> {
        let dir = PathBuf::from(std::env::var("LAB_DIR").map_err(io::Error::other)?);
        for sub in ["algorithms", "tests", "reports"] {
            fs::create_dir(dir.join(sub))?;
        }
        Ok(Self {
            dir,
            settings: serde_json::from_str(
                &std::env::var("LAB_SETTINGS").map_err(io::Error::other)?,
            )?,
            rust: std::env::var("LAB_RUST").map_err(io::Error::other)?,
            state: Mutex::default(),
        })
    }
    pub fn call(self: &Arc<Self>, method: &str, args: V) -> io::Result<V> {
        let invoked = monotonic();
        let mut s = self
            .state
            .lock()
            .map_err(|_| io::Error::other("state unavailable"))?;
        let field = |key: &str| args[key].as_str().unwrap_or_default();
        let aid = field("algorithm_id");
        let tid = field("test_id");
        let rid = field("report_id");
        let busy = json!({"status":"busy"});
        let missing = json!({"status":"not_found"});
        let invalid = json!({"status":"invalid_input"});
        let active = |r: &&V| r["status"] == "pending";
        let algorithms = self.dir.join("algorithms");
        let tests = self.dir.join("tests");
        let reports = self.dir.join("reports");
        Ok(match method {
            "get_lab_settings" => self.settings.clone(),
            "list_algorithms" => json!(s.algorithms.values().collect::<Vec<_>>()),
            "list_tests" => json!(
                s.tests
                    .values()
                    .filter(|t| args["algorithm_id"].is_null() || t["algorithm_id"] == aid)
                    .collect::<Vec<_>>()
            ),
            "list_reports" => json!(s.reports.values().collect::<Vec<_>>()),
            "create_algorithm" => {
                let name = field("filename");
                let ext = match field("language") {
                    "java" => "java",
                    "c" => "c",
                    "rust" => "rs",
                    "python" => "py",
                    _ => return Ok(invalid),
                };
                if !valid(name)
                    || name.rsplit_once('.').map(|p| p.1) != Some(ext)
                    || field("source").is_empty()
                {
                    return Ok(invalid);
                }
                let id = new_id()?;
                fs::write(algorithms.join(&id), field("source"))?;
                let meta = json!({"algorithm_id":id,"filename":name,"language":field("language")});
                s.algorithms.insert(id, meta.clone());
                meta
            }
            "create_test" => {
                if !s.algorithms.contains_key(aid) {
                    return Ok(missing);
                }
                if !valid(field("input_filename")) {
                    return Ok(invalid);
                }
                let id = new_id()?;
                fs::write(tests.join(&id), field("input_data"))?;
                let meta = json!({"test_id":id,"algorithm_id":aid,"input_filename":field("input_filename")});
                s.tests.insert(id, meta.clone());
                meta
            }
            "delete_algorithm" | "delete_test" | "delete_report" => {
                let key = match method {
                    "delete_algorithm" => "algorithm_id",
                    "delete_test" => "test_id",
                    _ => "report_id",
                };
                if s.reports
                    .values()
                    .filter(active)
                    .any(|r| r[key] == args[key])
                {
                    return Ok(busy);
                }
                match method {
                    "delete_algorithm" => {
                        if !s.algorithms.contains_key(aid) {
                            return Ok(missing);
                        }
                        let linked: Vec<_> = s
                            .tests
                            .iter()
                            .filter(|(_, t)| t["algorithm_id"] == aid)
                            .map(|(k, _)| k.clone())
                            .collect();
                        for id in linked {
                            fs::remove_file(tests.join(&id))?;
                            s.tests.remove(&id);
                        }
                        fs::remove_file(algorithms.join(aid))?;
                        s.algorithms.remove(aid);
                    }
                    "delete_test" => {
                        if !s.tests.contains_key(tid) {
                            return Ok(missing);
                        }
                        fs::remove_file(tests.join(tid))?;
                        s.tests.remove(tid);
                    }
                    _ => {
                        let Some(meta) = s.reports.get(rid) else {
                            return Ok(missing);
                        };
                        if meta["status"] != "publication_failed" {
                            fs::remove_file(reports.join(meta["file"].as_str().unwrap()))?;
                        }
                        s.reports.remove(rid);
                    }
                }
                json!({"status":"deleted"})
            }
            "run_tests" => {
                let Some(test) = s.tests.get(tid) else {
                    return Ok(missing);
                };
                let aid = test["algorithm_id"].as_str().unwrap();
                let algorithm = &s.algorithms[aid];
                let filename = algorithm["filename"].as_str().unwrap();
                let stem = filename.rsplit_once('.').unwrap().0;
                let id = utc()?;
                if s.issued.contains(&id)
                    || s.reports.values().filter(active).count()
                        >= self.settings["max_concurrent_runs"].as_u64().unwrap() as usize
                {
                    return Ok(busy);
                }
                let file = format!("{id}-{stem}.txt");
                let meta = json!({"report_id":id,"file":file,"algorithm_id":aid,"test_id":tid,"filename":filename,
 "language":algorithm["language"],"input_filename":test["input_filename"],"status":"pending"});
                // Reserve under the deletion lock before the worker reads either input.
                s.issued.insert(id.clone());
                s.reports.insert(id.clone(), meta.clone());
                let lab = Arc::clone(self);
                let path = reports.join(file);
                let response = json!({"report_id":id});
                tokio::task::spawn_blocking(move || lab.finish(meta, path, invoked));
                response
            }
            _ => {
                let Some(meta) = s.reports.get(rid) else {
                    return Ok(missing);
                };
                if meta["status"] == "pending" {
                    return Ok(json!({"status":"pending"}));
                }
                if meta["status"] == "publication_failed" {
                    return Ok(meta.clone());
                }
                let report: V = serde_json::from_slice(&fs::read(
                    reports.join(meta["file"].as_str().unwrap()),
                )?)?;
                if method == "retrieve_report" {
                    report
                } else {
                    let key = match method {
                        "algorithm_cpu" => "cpu",
                        "algorithm_ram" => "ram",
                        _ => "disk",
                    };
                    let mut result = json!({"report_id":rid,"status":report["status"],"baseline":report["baseline"][key],
 "execution":report["execution"]["metrics"][key],"window_seconds":report["execution"]["metrics"]["window_seconds"]});
                    if key == "ram" {
                        result["after_mib"] = report["after_mib"].clone();
                    }
                    if result["execution"].is_null() {
                        result["execution"] = json!({"unavailable":"no execution samples"});
                    }
                    result
                }
            }
        })
    }
    fn execute(&self, mut job: V, invoked: f64) -> io::Result<V> {
        let limit = self.settings["timeout"].as_f64().unwrap();
        job["deadline"] = json!(cutoff(invoked, limit));
        job["rust"] = json!(self.rust);
        job["settings"] = self.settings.clone();
        for (field, sub, key) in [
            ("source", "algorithms", "algorithm_id"),
            ("input_data", "tests", "test_id"),
        ] {
            job[field] = json!(fs::read_to_string(
                self.dir.join(sub).join(job[key].as_str().unwrap())
            )?);
        }
        let mut child = Command::new("sudo")
            .args(["-n", "unshare", "-m", "/usr/bin/python3", "runner.py"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(&serde_json::to_vec(&job)?)?;
        let out = child.wait_with_output()?;
        if !out.status.success() {
            return Err(io::Error::other("runner failed"));
        }
        Ok(serde_json::from_slice(&out.stdout)?)
    }
    fn finish(&self, mut meta: V, path: PathBuf, invoked: f64) {
        let mut report = self
            .execute(meta.clone(), invoked)
            .unwrap_or_else(|e| json!({"status":"failed","error":e.to_string()}));
        meta["status"] = report["status"].clone();
        report
            .as_object_mut()
            .unwrap()
            .extend(meta.as_object().unwrap().clone());
        report["settings"] = self.settings.clone();
        let id = meta["report_id"].as_str().unwrap().to_owned();
        let temp = path.with_extension("part");
        if let Err(err) = fs::write(&temp, report.to_string()).and_then(|_| fs::rename(temp, path))
        {
            eprintln!("publication error {id}: {err}");
            meta["status"] = json!("publication_failed");
        }
        eprintln!("run {id} {}", meta["status"]);
        self.state.lock().unwrap().reports.insert(id, meta);
    }
}
fn cutoff(invoked: f64, limit: f64) -> f64 {
    invoked + limit - (limit * 0.1).min(2.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        for name in ["", "..", "/a", "../a", "x/y", "-f", "x\\y", "a\0"] {
            assert!(!valid(name));
        }
        assert!(valid("sort.py"));
    }
    #[test]
    fn reserve_cleanup() {
        assert_eq!(cutoff(10., 180.), 188.);
        assert_eq!(cutoff(10., 5.), 14.5);
    }
}
