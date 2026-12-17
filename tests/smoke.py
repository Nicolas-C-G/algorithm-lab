"""Exercise Streamable HTTP from the host or inside the sandbox."""
import http.client
import json
import re
import sys
import time

headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}
serial = 0


def rpc(method, params, notify=False):
    global serial
    serial += 1
    msg = dict(jsonrpc="2.0", method=method, params=params)
    if not notify:
        msg["id"] = serial
    conn = http.client.HTTPConnection("127.0.0.1", 8080, timeout=8)
    conn.request("POST", "/mcp", json.dumps(msg), headers)
    res = conn.getresponse()
    if res.getheader("Mcp-Session-Id"):
        headers["Mcp-Session-Id"] = res.getheader("Mcp-Session-Id")
    data = res.read().decode()
    conn.close()
    assert res.status in (200, 202), (res.status, data)
    if not notify:
        if "text/event-stream" in res.getheader("Content-Type"):
            data = next(l[5:] for l in data.splitlines() if l.startswith("data:") and l[5:].strip())
        response = json.loads(data)
        assert "result" in response, response
        return response["result"]


def call(name, **args):
    result = rpc("tools/call", dict(name=name, arguments=args))
    assert not result.get("isError"), result
    return json.loads(result["content"][0]["text"])


def start(name, lang, source):
    alg = call("create_algorithm", filename=name, language=lang, source=source)["algorithm_id"]
    test = call("create_test", algorithm_id=alg, input_filename="numbers", input_data="123")["test_id"]
    for _ in range(30):
        t = time.monotonic()
        r = call("run_tests", test_id=test)
        if "report_id" in r:
            assert re.fullmatch(r"\d{8}-\d{6}", r["report_id"])
            return alg, test, r["report_id"], t
        assert r["status"] == "busy"
        time.sleep(.1)
    raise AssertionError("busy")


def wait(rid, t):
    while time.monotonic() - t < 181:
        report = call("retrieve_report", report_id=rid)
        if report["status"] != "pending":
            print(rid, report["status"], round(time.monotonic() - t, 3), flush=True)
            return report
        time.sleep(.15)
    raise AssertionError("no report")


rpc("initialize", dict(protocolVersion="2025-06-18", capabilities={},
                       clientInfo=dict(name="smoke", version="1")))
rpc("notifications/initialized", {}, True)
tools = rpc("tools/list", {})["tools"]
print(len(tools), call("get_lab_settings"), flush=True)
assert len(tools) == 16
if "empty" in sys.argv:
    assert not any(call("list_"+key) for key in ["reports","tests","algorithms"])
    print("empty session")
if "timeout" in sys.argv:
    a, b, rid, t = start("slow.py", "python", """import subprocess,time
subprocess.Popen(['python3','-c','import time;time.sleep(300)'])
print('partial',flush=True)
time.sleep(300)""")
    print("reserved", rid, flush=True)
    assert call("retrieve_report", report_id=rid)["status"] == "pending"
    for key, value in [("algorithm", a), ("test", b), ("report", rid)]:
        assert call("delete_" + key, **{key + "_id":value})["status"] == "busy"
    r = wait(rid, t)
    assert r["status"] == "timeout" and "partial" in r["execution"]["stdout"], r
if "suite" in sys.argv:
    assert call("retrieve_report", report_id="../secret")["status"] == "not_found"
    assert call("create_algorithm", filename="../a.py", language="python", source="1")["status"] == "invalid_input"
    for path in ["../x", "/etc", "a//b", ".", "no/parent"]:
        for name in ["mkdir", "cat"]:
            assert rpc("tools/call", dict(name=name, arguments={"path": path}))["isError"]
    assert not rpc("tools/call", dict(name="mkdir", arguments={"path": "dir"+str(time.time_ns())})).get("isError")
    for filename, lang, source in [
        ("sort.py", "python", """import os,sys,subprocess
assert len(sys.argv)==2 and not os.path.exists('/home/agent')
assert not os.path.exists('/run/algorithm-lab')
subprocess.run(['python3','-c','open("child","wb").write(bytes(4096))'],check=True)
print(open(sys.argv[1]).read())
print("stderr",file=sys.stderr)"""),
        ("sort.c", "c", '#include <stdio.h>\nint main(int n,char **v){int x; if(n!=2)return 1; fscanf(fopen(v[1],"r"),"%d",&x);printf("%d",x);}'),
        ("Sort.java", "java", 'import java.nio.file.*; public class Sort {public static void main(String[] a)throws Exception{System.out.println(Files.readString(Path.of(a[0])));}}'),
        ("sort.rs", "rust", 'fn main(){print!("{}",std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap());}'),
    ]:
        a, b, rid, t = start(filename, lang, source)
        other = call("create_test", algorithm_id=a, input_filename="second", input_data="456")
        assert len(call("list_tests", algorithm_id=a)) == 2
        r = wait(rid, t)
        assert r["status"] == "completed" and r["execution"]["stdout"].strip() == "123", r
        assert r["file"] == rid + "-" + filename.split(".")[0] + ".txt"
        if lang == "python":
            assert r["execution"]["stderr"] == "stderr\n"
        for key in ["cpu", "ram", "disk"]:
            m = call("algorithm_" + ("disk_usage" if key == "disk" else key), report_id=rid)
            assert m["execution"] == r["execution"]["metrics"][key]
        assert call("delete_algorithm", algorithm_id=a)["status"] == "deleted"
        assert not call("list_tests", algorithm_id=a)
        assert call("retrieve_report", report_id=rid) == r
        assert call("delete_report", report_id=rid)["status"] == "deleted"
        assert call("retrieve_report", report_id=rid)["status"] == "not_found"
    for args, status in [(("broken.c","c","bad syntax"), "build_failed"),
                         (("failure.py","python","raise SystemExit(7)"),"failed"),
                         (("large.py","python","print('x'*3000000)"),"output_limit")]:
        a, b, rid, t = start(*args)
        r = wait(rid, t)
        assert r["status"] == status, r["status"]
        if status == "failed":
            assert r["execution"]["exit_status"] == 7
    print("suite passed")
if "repeat" in sys.argv:
    alg = call("create_algorithm",filename="choose.py",language="python",
               source="import sys;print(open(sys.argv[1]).read())")["algorithm_id"]
    ids = [call("create_test",algorithm_id=alg,input_filename="one",input_data=v)["test_id"]
           for v in ["other", "chosen"]]
    reports = []
    for _ in range(2):
        time.sleep(1.05)
        t = time.monotonic()
        rid = call("run_tests",test_id=ids[1])["report_id"]
        reports.append(rid)
        r = wait(rid,t)
        assert r["execution"]["stdout"] == "chosen\n"
    assert len(set(reports)) == 2
    assert {r["report_id"] for r in call("list_reports") if r["algorithm_id"] == alg} == set(reports)
    assert call("delete_test",test_id=ids[1])["status"] == "deleted"
    print("selection and repetition passed")
if "restart" in sys.argv:
    print(start("linger.py","python","import time;time.sleep(300)"))
    time.sleep(.4)
    assert any(r["status"]=="pending" for r in call("list_reports"))
if "files" in sys.argv:
    # Run this fixture inside the sandbox only, alongside the server.
    from pathlib import Path
    import os
    import tempfile
    root = Path("/run/algorithm-lab/data")
    with tempfile.TemporaryDirectory(dir=root) as base:
        directory = Path(base)
        (directory / "limit").write_bytes(b"x" * 65536)
        (directory / "large").write_bytes(b"x" * 65537)
        (directory / "binary").write_bytes(bytes([255]))
        (directory / "link").symlink_to("/etc")
        os.mkfifo(directory / "pipe")
        for f in ["limit", "large", "binary", "link/passwd", "pipe"]:
            result = rpc("tools/call", dict(name="cat", arguments=dict(path=directory.name+"/"+f)))
            if f == "limit":
                assert result["content"][0]["text"] == "x"*65536
            else:
                assert result["isError"], f
    print("file restrictions passed")
if "child" in sys.argv:
    a,b,rid,t = start("child.py","python", """import subprocess
subprocess.run(["python3","-c","open('data','wb').write(bytes(1048576))"],check=True)""")
    report = wait(rid,t)
    io = report["execution"]["metrics"]["disk"]["waited_tree_io"]
    assert io["logical_write_bytes"] >= 1048576, io
    print("child I/O",io)
