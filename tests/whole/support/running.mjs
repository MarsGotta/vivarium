// What a test starts and leaves running: it ends with the test's own process, however that ends. When a run is interrupted, node
// stops each file with SIGTERM, which by itself would leave its app open, off the screen, with nobody to close it.
const running = new Set();

process.once('exit', () => running.forEach((child) => child.kill('SIGKILL')));
for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.once(signal, () => process.exit(1));

export function endsWithTheTest(child) {
  running.add(child);
  child.once('exit', () => running.delete(child));
  return child;
}
