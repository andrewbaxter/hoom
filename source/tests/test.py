import argparse
import http.server
import json
import os
import queue
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import urllib.parse
import xml.etree.ElementTree
import zipfile

FIREFOX_PREFS = {
    "devtools.debugger.remote-enabled": True,
    "devtools.debugger.prompt-connection": False,
    "devtools.chrome.enabled": True,
    "extensions.openPopupWithoutUserGesture.enabled": True,
    "extensions.background.idle.enabled": False,
    "browser.shell.checkDefaultBrowser": False,
    "browser.aboutwelcome.enabled": False,
    "browser.startup.homepage_override.mstone": "ignore",
    "datareporting.policy.dataSubmissionEnabled": False,
    "toolkit.telemetry.reportingpolicy.firstRun": False,
}
ACCOUNT_ID = "alice"
ACCOUNT_DISPLAY_NAME = "Alice Test"


def log(*args):
    print("[hoom test]", *args, flush=True)


def wait_for(description, f, timeout=30.0, interval=0.25):
    deadline = time.monotonic() + timeout
    last_err = None
    while time.monotonic() < deadline:
        try:
            v = f()
            if v:
                return v
        except Exception as e:
            last_err = e
        time.sleep(interval)
    raise TimeoutError(f"Timed out waiting for {description}" + (f" (last error: {last_err})" if last_err else ""))


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Sites:
    def __init__(self):
        self.ports = {k: free_port() for k in ["rp", "rp_malicious", "provider", "phishing"]}
        self.hits = {k: [] for k in self.ports}
        self.servers = []
        for name, port in self.ports.items():
            server = http.server.ThreadingHTTPServer(("127.0.0.1", port), self.handler(name))
            threading.Thread(target=server.serve_forever, daemon=True).start()
            self.servers.append(server)

    def origin(self, name):
        return f"http://localhost:{self.ports[name]}"

    def page(self, name, path):
        query = urllib.parse.urlparse(path).query
        provider = self.origin("provider")
        if name in ("rp", "rp_malicious"):
            if path.startswith("/oidc/initiate"):
                target = f"{provider}/authorize" if name == "rp" else f"{self.origin('phishing')}/phish"
                return 302, {"Location": f"{target}?{query}"}, ""
            meta = json.dumps({"providers": [provider], "initiate_login_uri": "/oidc/initiate"})
            return 200, {}, f"<html><head><title>{name}</title><meta name='hoom-login' content='{meta}'></head><body><h1>{name}</h1></body></html>"
        if name == "provider":
            if path.startswith("/.well-known/openid-configuration"):
                return 200, {"Content-Type": "application/json"}, json.dumps({
                    "issuer": provider,
                    "authorization_endpoint": f"{provider}/authorize",
                })
            if path.startswith("/favicon.ico"):
                return 404, {}, ""
            meta = json.dumps({"account_id": ACCOUNT_ID, "display_name": ACCOUNT_DISPLAY_NAME})
            return 200, {}, f"<html><head><title>provider</title><meta name='hoom-provider-account' content='{meta}'></head><body><h1>provider</h1></body></html>"
        return 200, {}, "<html><body><h1>phishing</h1></body></html>"

    def handler(self, name):
        sites = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                sites.hits[name].append(self.path)
                code, headers, body = sites.page(name, self.path)
                self.send_response(code)
                headers.setdefault("Content-Type", "text/html")
                for k, v in headers.items():
                    self.send_header(k, v)
                self.end_headers()
                self.wfile.write(body.encode())

            def log_message(self, *args):
                pass

        return Handler


class Rdp:
    def __init__(self, port, timeout=60.0):
        self.sock = wait_for(f"the Firefox debugger on port {port}", lambda: self.connect(port), timeout=timeout, interval=1)
        self.responses = {}
        self.eval_results = {}
        self.frames = {}
        self.cond = threading.Condition()
        threading.Thread(target=self.read_loop, daemon=True).start()
        self.response("root")

    @staticmethod
    def connect(port):
        s = socket.create_connection(("127.0.0.1", port), timeout=5)
        s.settimeout(None)
        first = s.recv(1, socket.MSG_PEEK)
        if not first:
            s.close()
            return None
        return s

    def read_loop(self):
        f = self.sock.makefile("rb")
        while True:
            length = b""
            while True:
                c = f.read(1)
                if not c:
                    return
                if c == b":":
                    break
                length += c
            packet = json.loads(f.read(int(length)))
            with self.cond:
                kind = packet.get("type")
                if kind == "target-available-form":
                    self.frames[packet["target"]["actor"]] = packet["target"]
                elif kind == "target-destroyed-form":
                    self.frames.pop(packet["target"]["actor"], None)
                elif kind == "evaluationResult":
                    self.eval_results[packet["resultID"]] = packet
                elif kind is None or "applicationType" in packet:
                    self.responses.setdefault(packet["from"], []).append(packet)
                self.cond.notify_all()

    def send(self, packet):
        data = json.dumps(packet).encode()
        self.sock.sendall(str(len(data)).encode() + b":" + data)

    def response(self, actor, timeout=60.0):
        with self.cond:
            if not self.cond.wait_for(lambda: self.responses.get(actor), timeout=timeout):
                raise TimeoutError(f"No response from {actor}")
            return self.responses[actor].pop(0)

    def request(self, actor, kind, **args):
        self.send({"to": actor, "type": kind, **args})
        resp = self.response(actor)
        if "error" in resp:
            raise RuntimeError(f"{actor} {kind}: {resp['error']}: {resp.get('message')}")
        return resp

    def grip_value(self, grip):
        if isinstance(grip, dict):
            if grip.get("type") == "longString":
                return self.request(grip["actor"], "substring", start=0, end=grip["length"])["substring"]
            if grip.get("type") == "undefined":
                return None
        return grip

    def eval(self, console_actor, body):
        text = f"(async () => JSON.stringify(await (async () => {{ {body} }})()))()"
        resp = self.request(console_actor, "evaluateJSAsync", text=text, mapped={"await": True})
        result_id = resp["resultID"]
        with self.cond:
            if not self.cond.wait_for(lambda: result_id in self.eval_results, timeout=60):
                raise TimeoutError("No evaluation result")
            result = self.eval_results.pop(result_id)
        if result.get("exceptionMessage"):
            raise RuntimeError(f"JS error: {result['exceptionMessage']}\nin: {body}")
        value = self.grip_value(result.get("result"))
        return None if value is None else json.loads(value)

    def install_addon(self, path):
        root = self.request("root", "getRoot")
        return self.request(root["addonsActor"], "installTemporaryAddon", addonPath=path)["addon"]["id"]

    def watch_addon(self, addon_id):
        addons = self.request("root", "listAddons")["addons"]
        descriptor = next(a for a in addons if a["id"] == addon_id)["actor"]
        watcher = self.request(descriptor, "getWatcher", isServerTargetSwitchingEnabled=True)["actor"]
        self.request(watcher, "watchTargets", targetType="frame")

    def frame(self, suffix, exclude=()):
        with self.cond:
            for actor, form in self.frames.items():
                if actor not in exclude and urllib.parse.urlparse(form.get("url", "")).path.endswith(suffix):
                    return form
        return None


class Extension:
    def __init__(self, rdp, messages, android_ui=None):
        self.rdp = rdp
        self.messages = messages
        self.android_ui = android_ui

    def msg(self, key):
        return self.messages[key]["message"]

    def background(self, body):
        form = wait_for("the background page", lambda: self.rdp.frame("/_generated_background_page.html"))
        return self.rdp.eval(form["consoleActor"], body)

    def open_tab(self, url):
        if self.android_ui is None:
            return self.background(f"return (await browser.tabs.create({{url: {json.dumps(url)}, active: true}})).id;")
        self.android_ui.show_url(url)
        return wait_for(f"a tab showing [{url}]", lambda: self.background(f"""
            const tabs = await browser.tabs.query({{active: true}});
            const tab = tabs.find((t) => t.url == {json.dumps(url)});
            return tab ? tab.id : null;
        """))

    def navigate(self, tab_id, url):
        self.background(f"await browser.tabs.update({tab_id}, {{url: {json.dumps(url)}, active: true}}); return true;")

    def tab_url(self, tab_id):
        return self.background(f"return (await browser.tabs.get({tab_id})).url;")

    def wait_tab_url(self, tab_id, description, pred, timeout=30):
        return wait_for(description, lambda: (lambda u: u if pred(u) else None)(self.tab_url(tab_id)), timeout=timeout)

    def wait_badge(self, tab_id, text):
        wait_for(f"badge [{text}]", lambda: self.background(f"return await browser.action.getBadgeText({{tabId: {tab_id}}});") == text)

    def open_popup(self, tab_id):
        with self.rdp.cond:
            existing = set(self.rdp.frames)
        if self.android_ui is None:
            self.background(f"await browser.tabs.update({tab_id}, {{active: true}}); await browser.action.openPopup(); return true;")
        else:
            self.android_ui.open_action_popup()
        return Popup(self.rdp, wait_for("the popup", lambda: self.rdp.frame("/popup.html", exclude=existing)))


class Popup:
    def __init__(self, rdp, form):
        self.rdp = rdp
        self.form = form

    def eval(self, body):
        return self.rdp.eval(self.form["consoleActor"], body)

    def wait_text(self, text, timeout=30):
        wait_for(f"popup text [{text}]", lambda: self.eval(f"return document.body.textContent.includes({json.dumps(text)});"), timeout=timeout)

    def close(self):
        self.rdp.send({"to": self.form["consoleActor"], "type": "evaluateJSAsync", "text": "setTimeout(() => window.close(), 0)"})
        with self.rdp.cond:
            if not self.rdp.cond.wait_for(lambda: self.form["actor"] not in self.rdp.frames, timeout=30):
                raise TimeoutError("Popup didn't close")

    def click(self, text):
        self.wait_text(text)
        clicked = self.eval(f"""
            const want = {json.dumps(text)};
            const leaves = [...document.body.querySelectorAll("*")].filter(
                (e) => e.textContent.includes(want) && ![...e.children].some((c) => c.textContent.includes(want)),
            );
            if (leaves.length == 0) return false;
            leaves[0].click();
            return true;
        """)
        if not clicked:
            raise RuntimeError(f"Nothing to click with text [{text}]")


def run_tests(ext, sites):
    provider = sites.origin("provider")

    log("provider page gets the register badge")
    tab = ext.open_tab(f"{provider}/account")
    ext.wait_badge(tab, ext.msg("badge_register"))

    log("popup records the account")
    popup = ext.open_popup(tab)
    popup.wait_text(ACCOUNT_DISPLAY_NAME)
    popup.click(ext.msg("register_button_add"))
    popup.wait_text(ext.msg("register_notice_existing"))
    popup.close()

    log("rp page gets the sign in badge")
    ext.navigate(tab, f"{sites.origin('rp')}/")
    ext.wait_badge(tab, ext.msg("badge_sign_in"))

    log("signing in sends the tab to the provider with iss and login_hint")
    popup = ext.open_popup(tab)
    popup.click(ACCOUNT_DISPLAY_NAME)
    url = ext.wait_tab_url(tab, "the provider authorization page", lambda u: u.startswith(f"{provider}/authorize"))
    query = urllib.parse.parse_qs(urllib.parse.urlparse(url).query)
    assert query == {"iss": [provider], "login_hint": [ACCOUNT_ID]}, query

    log("leaving the provider after login is allowed")
    ext.navigate(tab, f"{sites.origin('phishing')}/after-login")
    ext.wait_tab_url(tab, "the post-login navigation", lambda u: u.startswith(sites.origin("phishing")))

    log("an rp redirecting the login elsewhere is blocked")
    ext.navigate(tab, f"{sites.origin('rp_malicious')}/")
    ext.wait_badge(tab, ext.msg("badge_sign_in"))
    popup = ext.open_popup(tab)
    popup.click(ACCOUNT_DISPLAY_NAME)
    ext.wait_tab_url(tab, "the blocked page", lambda u: u.startswith("moz-extension://") and "/blocked.html" in u)
    phished = [h for h in sites.hits["phishing"] if h.startswith("/phish")]
    assert phished == [], phished

    log("all tests passed")


def desktop(args, ext_dir, sites):
    profile = tempfile.mkdtemp(prefix="hoom-test-profile-")
    try:
        with open(os.path.join(profile, "user.js"), "w") as f:
            for k, v in FIREFOX_PREFS.items():
                f.write(f"user_pref({json.dumps(k)}, {json.dumps(v)});\n")
        port = free_port()
        firefox = subprocess.Popen(
            [args.firefox, "--headless", "--no-remote", "--profile", profile, "--start-debugger-server", str(port), "about:blank"],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        try:
            rdp = Rdp(port)
            addon_id = rdp.install_addon(ext_dir)
            rdp.watch_addon(addon_id)
            run_tests(Extension(rdp, load_messages(ext_dir)), sites)
        finally:
            firefox.terminate()
            firefox.wait(30)
    finally:
        shutil.rmtree(profile, ignore_errors=True)


class AndroidUi:
    def __init__(self, adb, package, extension_name):
        self.adb = adb
        self.package = package
        self.extension_name = extension_name

    def nodes(self):
        self.adb("shell", "uiautomator", "dump", "/sdcard/hoom-ui.xml", check=False)
        try:
            root = xml.etree.ElementTree.fromstring(self.adb("exec-out", "cat", "/sdcard/hoom-ui.xml", check=False))
        except xml.etree.ElementTree.ParseError:
            return []
        out = []
        for node in root.iter("node"):
            bounds = [int(x) for x in node.get("bounds").replace("][", ",").strip("[]").split(",")]
            label = (node.get("text") or node.get("content-desc") or "").strip()
            out.append((label, bounds))
        return out

    def tap(self, bounds):
        self.adb("shell", "input", "tap", str((bounds[0] + bounds[2]) // 2), str((bounds[1] + bounds[3]) // 2))

    def tap_label(self, label):
        def find():
            matches = [b for l, b in self.nodes() if l == label]
            return max(matches, key=lambda b: b[2] - b[0]) if matches else None

        self.tap(wait_for(f"[{label}] on screen", find, timeout=20, interval=0.5))

    def dismiss_dialogs(self, timeout):
        labels = {"continue", "not now", "cancel", "close", "ok", "got it", "skip"}
        deadline = time.monotonic() + timeout
        quiet = 0
        while quiet < 3 and time.monotonic() < deadline:
            found = next((b for l, b in self.nodes() if l.lower() in labels), None)
            if found is None:
                quiet += 1
                time.sleep(1)
                continue
            quiet = 0
            self.tap(found)
            time.sleep(1)

    def show_url(self, url):
        self.adb("shell", "am", "start", "-a", "android.intent.action.VIEW", "-d", url, self.package)

    def open_action_popup(self):
        self.tap_label("More options")
        self.tap_label("Extensions")
        self.tap_label(self.extension_name)


def android(args, ext_dir, sites):
    def adb(*a, check=True):
        return subprocess.run([args.adb, "-s", args.serial, *a], check=check, capture_output=True, text=True).stdout

    package = args.package
    with open(os.path.join(ext_dir, "manifest.json")) as f:
        ui = AndroidUi(adb, package, json.load(f)["name"])
    for port in sites.ports.values():
        adb("reverse", f"tcp:{port}", f"tcp:{port}")
    config = tempfile.NamedTemporaryFile("w", suffix=".yaml", delete=False)
    config.write("prefs:\n" + "".join(f"  {k}: {json.dumps(v)}\n" for k, v in FIREFOX_PREFS.items()))
    config.close()
    os.chmod(config.name, 0o644)
    xpi = tempfile.NamedTemporaryFile(suffix=".xpi", delete=False)
    xpi.close()
    with zipfile.ZipFile(xpi.name, "w") as z:
        for dirpath, _, filenames in os.walk(ext_dir):
            for filename in filenames:
                path = os.path.join(dirpath, filename)
                with open(path, "rb") as f:
                    z.writestr(zipfile.ZipInfo(os.path.relpath(path, ext_dir), (1980, 1, 1, 0, 0, 0)), f.read())
    device_xpi = "/data/local/tmp/hoom-test.xpi"
    try:
        adb("push", config.name, f"/data/local/tmp/{package}-geckoview-config.yaml")
        adb("push", xpi.name, device_xpi)
        adb("shell", "am", "set-debug-app", "--persistent", package)
        adb("shell", "am", "force-stop", package)
        adb("shell", "monkey", "-p", package, "-c", "android.intent.category.LAUNCHER", "1")
        ui.dismiss_dialogs(60)
        socket_name = f"{package}/firefox-debugger-socket"
        wait_for("the Firefox debugger socket", lambda: f"@{socket_name}" in adb("shell", "cat", "/proc/net/unix"), timeout=120, interval=2)
        port = free_port()
        adb("forward", f"tcp:{port}", f"localabstract:{socket_name}")
        try:
            rdp = Rdp(port)
            addon_id = rdp.install_addon(device_xpi)
            ui.dismiss_dialogs(30)
            rdp.watch_addon(addon_id)
            run_tests(Extension(rdp, load_messages(ext_dir), android_ui=ui), sites)
        finally:
            adb("forward", "--remove", f"tcp:{port}", check=False)
    finally:
        adb("shell", "rm", "-f", device_xpi, check=False)
        os.unlink(config.name)
        os.unlink(xpi.name)
        for port in sites.ports.values():
            adb("reverse", "--remove", f"tcp:{port}", check=False)


def load_messages(ext_dir):
    with open(os.path.join(ext_dir, "_locales", "en", "messages.json")) as f:
        return json.load(f)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("ext_dir")
    sub = parser.add_subparsers(dest="target", required=True)
    p = sub.add_parser("desktop")
    p.add_argument("--firefox", default="firefox")
    p = sub.add_parser("android")
    p.add_argument("--adb", default="adb")
    p.add_argument("--serial", required=True)
    p.add_argument("--package", default="org.mozilla.firefox")
    args = parser.parse_args()
    sites = Sites()
    {"desktop": desktop, "android": android}[args.target](args, os.path.abspath(args.ext_dir), sites)


if __name__ == "__main__":
    try:
        main()
    except Exception as e:
        log("FAILED:", e)
        sys.exit(1)
