// The app's configuration is app.json. A screenshot build that holds the iPad in one orientation (EXPO_PUBLIC_E2E_ORIENTATION, read by
// src/e2e/orientation.ts) also asks iOS for the whole screen: while the app can be resized, iOS takes an orientation lock as a mere
// preference and keeps the window as it is. A normal build is app.json with the notices added to
// its bundle, and keeps Split View and Slide Over.
const withNotices = require('./plugins/with-notices');

module.exports = ({ config }) =>
  withNotices(
    process.env.EXPO_PUBLIC_E2E === '1' && process.env.EXPO_PUBLIC_E2E_ORIENTATION
      ? { ...config, ios: { ...config.ios, requireFullScreen: true } }
      : config,
  );
