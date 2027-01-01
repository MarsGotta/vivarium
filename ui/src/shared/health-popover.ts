/** The popover of Salud, which other screens send her to. */
export const HEALTH_POPOVER = 'project-health-details';

export function showHealth(): void {
  document.getElementById(HEALTH_POPOVER)?.showPopover();
}
