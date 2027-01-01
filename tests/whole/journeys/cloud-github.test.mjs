// «Copia en la nube» (P25) at GitHub, against the journeys' own GitHub on this computer.
import assert from 'node:assert/strict';
import { existsSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { device, folderFor, openPage, says, words } from '../support/cloud.mjs';
import { CODE, fakeGithub } from '../support/fake-github.mjs';
import { click, welcome } from '../support/new-tree.mjs';
import { git } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

async function signIn(browser) {
  await click(browser, 'Conectar');
  await says(browser, 'En GitHub');
  await click(browser, 'Seguir');
}

test('E116 · she enters with a code in the browser, and Vivarium makes a private copy and uploads the work', async (t) => {
  const github = await fakeGithub(t);
  const { browser } = await device(t, { env: github.env });
  await openPage(browser);
  await says(browser, 'Necesitas una cuenta de GitHub');
  await signIn(browser);
  await says(browser, CODE);
  await says(browser, 'Vivarium no ve tu contraseña');
  await eventually(() => github.opened(), (log) => log.includes('/login/device'), { message: 'the page of the code opening' });
  assert.deepEqual(github.names(), []);
  github.answer('granted');
  await says(browser, 'Al día');
  const [name] = github.names();
  assert.match(git(github.copyOf(name), 'ls-tree', '-r', '--name-only', 'main'), /tidewater\/index\.md/);
  await click(browser, 'Más opciones de la copia');
  await says(browser, 'GitHub · cuenta nora');
  await page(browser, 'click', 'Ver la copia en GitHub');
  await eventually(() => github.opened(), (log) => log.includes(`/nora/${name}`), { message: 'the page of the copy opening' });
});

test('E116 · E118 · entering does not put Vivarium in her account: it says what is missing, and goes on when she comes back', async (t) => {
  const github = await fakeGithub(t);
  github.installed(false);
  const { browser } = await device(t, { env: github.env });
  await openPage(browser);
  await signIn(browser);
  await says(browser, CODE);
  github.answer('granted');
  await says(browser, 'Falta un paso en GitHub');
  await says(browser, 'instala Vivarium en tu cuenta');
  if (process.env.SHOTS) await browser.saveScreenshot(path.join(process.env.SHOTS, 'install.png'));
  await click(browser, 'Abrir GitHub');
  await eventually(() => github.opened(), (log) => log.includes('/installations/new'), { message: 'the page where it is installed opening' });
  assert.deepEqual(github.names(), []);
  github.installed(true);
  // What coming back to the window does, which a window off every screen cannot do.
  await browser.execute(() => window.dispatchEvent(new Event('focus')));
  await says(browser, 'Al día');
  assert.equal(github.names().length, 1);
});

test('E128 · an account with no copy offers another one, or to start in a new folder', async (t) => {
  const github = await fakeGithub(t);
  const app = await launchApp(undefined, { env: { ...github.env, VIVARIUM_DEBUG_DEVICE: 'iPhone' } });
  t.after(() => app.close());
  await welcome(app.browser);
  await click(app.browser, 'Traer mi espacio');
  await says(app.browser, CODE);
  github.answer('granted');
  await says(app.browser, 'No hay ninguna copia en esta cuenta');
  await says(app.browser, 'Has entrado como nora. Puede que la hicieras con otra cuenta.');
  await click(app.browser, 'Usar otra cuenta');
  await says(app.browser, CODE);
  github.answer('granted');
  await says(app.browser, 'No hay ninguna copia en esta cuenta');
  await click(app.browser, 'Empezar en una carpeta nueva');
  await says(app.browser, 'Crear el espacio');
});

test('E118 · a code that expired or a permission refused says so, can be tried again and uploads nothing', async (t) => {
  const github = await fakeGithub(t);
  const { browser } = await device(t, { env: github.env });
  await openPage(browser);
  await signIn(browser);
  await says(browser, CODE);
  github.answer('expired_token');
  await says(browser, 'Este código ya no sirve');
  await click(browser, 'Pedir otro código');
  await says(browser, CODE);
  github.answer('access_denied');
  await says(browser, 'GitHub no nos ha dejado entrar');
  await says(browser, 'No se ha subido nada');
  await click(browser, 'Volver a intentarlo');
  await says(browser, CODE);
  // The page has its own «Atrás» behind the dialog: this is the dialog's.
  await eventually(() => page(browser, 'click', 'Atrás', 'dialog'), () => true);
  await says(browser, '¿Dónde guardamos tu copia?');
  assert.deepEqual(github.names(), []);
});

test('E128 · a second device enters at GitHub, sees the copy and brings the space', async (t) => {
  const github = await fakeGithub(t);
  const mac = await device(t, { env: github.env });
  await openPage(mac.browser);
  await signIn(mac.browser);
  github.answer('granted');
  await says(mac.browser, 'Al día');

  const folder = folderFor(t, 'brought');
  const phone = await launchApp(undefined, { env: { ...github.env, VIVARIUM_DEBUG_DEVICE: 'iPhone', VIVARIUM_DEBUG_PICK_FOLDER: folder } });
  t.after(() => phone.close());
  await welcome(phone.browser);
  await click(phone.browser, 'Traer mi espacio');
  await says(phone.browser, CODE);
  github.answer('granted');
  await says(phone.browser, 'Tu copia en GitHub');
  await says(phone.browser, 'Has entrado como nora');
  await click(phone.browser, 'Cambiar…');
  await says(phone.browser, path.basename(folder));
  await click(phone.browser, 'Traer mi espacio');
  await click(phone.browser, 'Ir a la Biblioteca');
  await eventually(() => readdirSync(folder), (names) => names.includes('tidewater'), { message: 'the trees' });
  assert.ok(existsSync(path.join(folder, 'vivarium.yml')));
  assert.doesNotMatch(await words(phone.browser), /ghu_access/);
});
