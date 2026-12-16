"""Exercise the actual updater download/verification path against a loopback TLS server.

Needs Python 3.11+, cryptography, local npm ci dependencies and a built Windows installer.
No installation. Generates new signing keys each run and drops them before starting HTTP.
"""
import argparse
from datetime import datetime, timezone, timedelta
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import ipaddress
import json
import os
from pathlib import Path
import ssl
import subprocess
import tempfile
import threading

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import rsa
from cryptography.x509.oid import NameOID, ExtendedKeyUsageOID

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def generate_tls(path):
    def issue_cert(name, key, parent, issuer_key, ca):
        now = datetime.now(timezone.utc)
        cert = (x509.CertificateBuilder()
                .subject_name(name).issuer_name(parent).public_key(key.public_key())
                .serial_number(x509.random_serial_number())
                .not_valid_before(now - timedelta(hours=1)).not_valid_after(now + timedelta(hours=1))
                .add_extension(x509.BasicConstraints(ca=ca, path_length=None), critical=True))
        if not ca:
            cert = cert.add_extension(x509.SubjectAlternativeName([
                x509.IPAddress(ipaddress.ip_address("127.0.0.1"))]), critical=False)
            cert = cert.add_extension(x509.ExtendedKeyUsage([ExtendedKeyUsageOID.SERVER_AUTH]), critical=False)
        return cert.sign(issuer_key, hashes.SHA256()).public_bytes(serialization.Encoding.PEM)
    root_key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    tls_key = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    name = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, "Workbench ephemeral local CA")])
    host = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, "127.0.0.1")])
    ca = path / "root.pem"
    ca.write_bytes(issue_cert(name, root_key, name, root_key, True))
    leaf = path / "leaf.pem"
    leaf.write_bytes(issue_cert(host, tls_key, name, root_key, False) + tls_key.private_bytes(
        serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(leaf)
    leaf.unlink()
    return ca, context


def sign(path, installer, version):
    # Keep stdout and stderr out of logs: the CLI can print key material.
    cli = ROOT / "node_modules/@tauri-apps/cli/tauri.js"
    def signer(*args):
        subprocess.run(["node", cli, "signer", *args], check=True, cwd=path,
                       env={k:v for k,v in os.environ.items() if not k.startswith("TAURI_SIGNING_")},
                       stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    private = path / "test.key"
    pub = path / "test.key.pub"
    payload = path / "test.exe"
    sig = path / "test.exe.sig"
    payload.write_bytes(installer)
    signer("generate", "--ci", "-w", private)
    public_key = pub.read_text().strip()
    signer("sign", "-f", private, "--app-version", version, payload)
    good = sig.read_text().strip()
    sig.unlink()
    signer("sign", "-f", private, payload)
    old = sig.read_text().strip()
    sig.unlink()
    private.unlink()
    pub.unlink()
    signer("generate", "--ci", "-w", private)
    signer("sign", "-f", private, "--app-version", version, payload)
    bad = sig.read_text().strip()
    private.unlink()
    return public_key, good, old, bad


def test(path, exe, version):
    installer = exe.read_bytes()
    if not installer.startswith(b"MZ"):
        raise ValueError("Expected a Windows installer")
    key, good, old, bad = sign(path, installer, version)
    ca, tls = generate_tls(path)

    class Feed(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path not in data:
                self.send_error(404)
                return
            payload = data[self.path]
            self.send_response(200)
            self.send_header("Content-Length",str(len(payload)))
            self.send_header("Content-Type","application/json" if self.path.endswith(".json") else "application/octet-stream")
            self.end_headers()
            self.wfile.write(payload)

    with ThreadingHTTPServer(("127.0.0.1",0), Feed) as server:
        server.socket = tls.wrap_socket(server.socket, server_side=True)
        base = f"https://127.0.0.1:{server.server_port}"
        def manifest(ver=version, signature=good, source=base+"/setup.exe"):
            return json.dumps(dict(version=ver,signature=signature,url=source,notes="Workbench QA")).encode()
        data = {
            "/setup.exe":installer,
            "/broken.exe":installer[:-1] + bytes([installer[-1]^1]),
            "/valid.json":manifest(),
            "/old.json":manifest(ver="0.0.1"),
            "/corrupt.json":manifest(source=base+"/broken.exe"),
            "/wrong-key.json":manifest(signature=bad),
            "/unsigned-version.json":manifest(signature=old),
            "/false-version.json":manifest(ver="9.9.9"),
            "/moved.json":manifest(source="https://example.invalid/forbidden.exe"),
        }
        threading.Thread(target=server.serve_forever,daemon=True).start()
        print("Installer SHA256",sha256(installer).hexdigest(),flush=True)
        try:
            subprocess.run(["cargo","test","--offline","--locked","local_signed_update","--","--ignored","--nocapture"],
                           check=True,cwd=HERE,env=dict(os.environ,WB_TEST_SOURCE=base,WB_TEST_KEY=key,
                           WB_TEST_CA=str(ca),WB_TEST_INSTALLER=str(exe),WB_TEST_VERSION=version))
        finally:
            server.shutdown()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("installer", type=Path)
    parser.add_argument("--version", default="0.1.0")
    args = parser.parse_args()
    tmp = ROOT / "tmp/updater"
    tmp.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=tmp) as path:
        test(Path(path), args.installer.resolve(strict=True), args.version)
