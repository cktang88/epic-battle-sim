#!/usr/bin/env python3
"""Run one shell command on a RunPod pod through its GoTTY web terminal (HTTPS/websocket only, so it
works from sandboxes where SSH/TCP egress is blocked).

  export RUNPOD_TERM_URL='https://<podid>-<port>.proxy.runpod.net/<secret-path>/'   # never commit this
  scripts/runpod/pod.py 'nproc' [timeout_s]
  scripts/runpod/pod.py --put <local file> <remote path>     # verified upload (sha256)

Prints the command's output and exits with its exit code. Needs `pip install websocket-client`.
"""
import base64, json, os, re, sys, time, uuid

import websocket

def run(cmd, tmo=600):
    """Run cmd on the pod; returns (exit code, output)."""
    tag = uuid.uuid4().hex[:10]
    ws = websocket.create_connection(ws_url, subprotocols=["webtty"], timeout=30, sslopt=ssl)
    ws.send(json.dumps({"Arguments": "", "AuthToken": os.environ.get("RUNPOD_TERM_TOKEN", "")}))
    ws.send("3" + json.dumps({"columns": 250, "rows": 50}))
    # the end marker is split in the command so the echoed command line never matches it
    script = f'stty -echo 2>/dev/null; ( {cmd} ) 2>&1; echo "__E""ND_{tag}_$?__"\n'
    # large websocket frames get dropped: send the input in small pieces
    for k in range(0, len(script), 200):
        ws.send("1" + script[k : k + 200])
        time.sleep(0.005)
    buf, t0 = "", time.time()
    while time.time() - t0 < tmo:
        try:
            m = ws.recv()
        except websocket.WebSocketTimeoutException:
            continue
        if isinstance(m, bytes):
            m = m.decode(errors="replace")
        if m[:1] != "1":
            continue
        buf += base64.b64decode(m[1:]).decode(errors="replace")
        mm = re.search(rf"__END_{tag}_(\d+)__", buf)
        if mm:
            out = buf[: mm.start()]
            k = out.find(f'ND_{tag}_$?__"')
            if k >= 0:
                out = out[out.find("\n", k) + 1 :]
            out = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\r", "", out)
            ws.close()
            return int(mm.group(1)), out
    ws.close()
    return 124, "[timeout]\n" + buf[-2000:]


def put(local, remote, chunk=1500):
    """Upload a file as base64 in chunks, checking each chunk's size (the terminal can drop bytes)."""
    import hashlib
    data = open(local, "rb").read()
    b = base64.b64encode(data).decode()
    tmp = remote + ".b64part"
    run(f"rm -f {tmp}; : > {tmp}", 30)
    have = 0
    while have < len(b):
        c = b[have : have + chunk]
        for _ in range(5):
            rc, out = run(f"printf %s {c} >> {tmp}; wc -c < {tmp}", 30)
            got = int(re.findall(r"\d+", out)[-1]) if re.findall(r"\d+", out) else -1
            if got == have + len(c):
                break
            run(f"truncate -s {have} {tmp}", 30)
        else:
            sys.exit(f"upload failed at byte {have}")
        have += len(c)
    want = hashlib.sha256(data).hexdigest()
    rc, out = run(f"base64 -d {tmp} > {remote} && rm -f {tmp} && sha256sum {remote}", 30)
    if want not in out:
        sys.exit("upload checksum mismatch")
    print(f"uploaded {len(data)} bytes -> {remote}")


url = os.environ.get("RUNPOD_TERM_URL")
if not url:
    # local, untracked (never commit it): ~/.config/runpod_term_url holds the web-terminal URL
    f = os.path.expanduser("~/.config/runpod_term_url")
    if os.path.exists(f):
        url = open(f).read().strip()
if not os.environ.get("SSL_CERT_FILE") and os.path.exists("/root/.ccr/ca-bundle.crt"):
    os.environ["SSL_CERT_FILE"] = "/root/.ccr/ca-bundle.crt"
if not url:
    sys.exit("set RUNPOD_TERM_URL to the pod's web-terminal URL (see scripts/runpod/README.md)")
ws_url = re.sub(r"^http", "ws", url.rstrip("/")) + "/ws"
ssl = {"ca_certs": os.environ["SSL_CERT_FILE"]} if os.environ.get("SSL_CERT_FILE") else {}
if sys.argv[1] == "--put":
    put(sys.argv[2], sys.argv[3])
    sys.exit(0)
rc, out = run(sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 600)
sys.stdout.write(out)
sys.exit(rc)
