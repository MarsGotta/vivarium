// THIRD_PARTY_NOTICES.md goes inside the app's bundle as a file, so the notices of what the app carries travel with it.
const path = require('node:path');
const { IOSConfig, withXcodeProject } = require('expo/config-plugins');

const NOTICES = 'THIRD_PARTY_NOTICES.md';

/** Adds the file to what the app's target copies, once. `filepath` is from the folder of the Xcode project. */
function addNotices(project, projectName, filepath) {
  if (project.hasFile(filepath)) return project;
  return IOSConfig.XcodeUtils.addResourceFileToGroup({ filepath, groupName: projectName, project, isBuildFile: true, verbose: false });
}

module.exports = (config) =>
  withXcodeProject(config, (mod) => {
    const { platformProjectRoot, projectRoot, projectName } = mod.modRequest;
    const filepath = path.relative(platformProjectRoot, path.join(projectRoot, '..', NOTICES));
    mod.modResults = addNotices(mod.modResults, projectName, filepath);
    return mod;
  });
module.exports.addNotices = addNotices;
