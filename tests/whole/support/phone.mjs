// A phone for the pairing journeys, made of Node's own TLS (OpenSSL) so that the Mac's channel is tried against a stack that
// is not the one it was written with: a self-signed ECDSA certificate on a named curve (macOS's LibreSSL writes explicit parameters unless told) that is not a certificate authority (the Mac's verifier, like any web PKI one, refuses one that is), TLS 1.3 only, the Mac pinned by the fingerprint of the QR
// code, and the length-prefixed JSON frames of crates/engine/src/phone/link/wire.rs.
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import tls from 'node:tls';

/** A new key and certificate for a phone called `name`. */
export function makePhone(name) {
  const folder = mkdtempSync(path.join(tmpdir(), 'vivarium-phone-'));
  try {
    execFileSync('/usr/bin/openssl', [
      'req', '-x509', '-newkey', 'ec', '-pkeyopt', 'ec_paramgen_curve:prime256v1', '-pkeyopt', 'ec_param_enc:named_curve', '-nodes', '-days', '2',
      '-subj', `/CN=${name}`, '-addext', 'basicConstraints=critical,CA:FALSE', '-keyout', path.join(folder, 'key.pem'), '-out', path.join(folder, 'cert.pem'),
    ], { stdio: 'ignore' });
    return { name, key: readFileSync(path.join(folder, 'key.pem')), cert: readFileSync(path.join(folder, 'cert.pem')) };
  } finally {
    rmSync(folder, { recursive: true });
  }
}

/** Opens the channel to the Mac at `port` and checks the certificate it shows against `fingerprint`; resolves `null` when the Mac refuses. */
export function connect(phone, { port, fingerprint, host = '127.0.0.1' }) {
  return new Promise((resolve, reject) => {
    const socket = tls.connect({
      host, port, key: phone.key, cert: phone.cert, minVersion: 'TLSv1.3', maxVersion: 'TLSv1.3',
      rejectUnauthorized: false, servername: 'vivarium.invalid',
    }, () => {
      const shown = createHash('sha256').update(socket.getPeerCertificate().raw).digest('hex');
      if (shown !== fingerprint) {
        socket.destroy();
        reject(new Error(`the Mac showed ${shown}, not ${fingerprint}`));
        return;
      }
      resolve(socket);
    });
    socket.once('error', (error) => resolve(error.code === 'ECONNREFUSED' ? null : reject(error) ?? null));
  });
}

/** Sends one request and returns the Mac's answer, or `null` when it closes without one. */
export function ask(socket, request) {
  return new Promise((resolve) => {
    let received = Buffer.alloc(0);
    const finish = (value) => {
      socket.removeAllListeners('data');
      resolve(value);
    };
    socket.on('data', (chunk) => {
      received = Buffer.concat([received, chunk]);
      if (received.length >= 4 && received.length >= 4 + received.readUInt32BE(0)) {
        finish(JSON.parse(received.subarray(4, 4 + received.readUInt32BE(0)).toString('utf8')));
      }
    });
    socket.once('close', () => finish(null));
    socket.once('error', () => finish(null));
    const body = Buffer.from(JSON.stringify(request));
    const head = Buffer.alloc(4);
    head.writeUInt32BE(body.length);
    socket.write(Buffer.concat([head, body]));
  });
}

/** One whole exchange on a new connection: `null` when the Mac does not answer it. */
export async function exchange(phone, where, request) {
  const socket = await connect(phone, where);
  if (!socket) return null;
  try {
    return await ask(socket, request);
  } finally {
    socket.destroy();
  }
}
