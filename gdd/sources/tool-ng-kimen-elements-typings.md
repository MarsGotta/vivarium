---
source: https://registry.npmjs.org/@kimen/elements/-/elements-0.10.0.tgz (dist/components/ki-alert.d.ts, dist/types/components.d.ts)
date: 2026-12-08
---

# @kimen/elements 0.10.0: global tag map and typed addEventListener

Retrieved 2026-12-08: the 0.10.0 tarball was unpacked in a scratch folder. Excerpts are verbatim; line numbers refer to the unpacked files.

## dist/components/ki-alert.d.ts

(lines 1-14 of the source file)

~~~~~
import type { Components, JSX } from "../types/components.js";

export interface KiAlert extends Components.KiAlert, HTMLElement {}
export const KiAlert: {
    prototype: KiAlert;
    new (): KiAlert;
};
/**
 * Used to define this component and all nested components recursively.
 */
export const defineCustomElement: () => void;
// <kimen:direct-types>
export type { KiAlertTone } from '../types/components/ki-alert/ki-alert.tone.js';
// </kimen:direct-types>
~~~~~

## dist/types/components.d.ts: HTMLKiAlertElement

(lines 9685-9694 of the source file)

~~~~~
    interface HTMLKiAlertElement extends Components.KiAlert, HTMLStencilElement {
        addEventListener<K extends keyof HTMLKiAlertElementEventMap>(type: K, listener: (this: HTMLKiAlertElement, ev: KiAlertCustomEvent<HTMLKiAlertElementEventMap[K]>) => any, options?: boolean | AddEventListenerOptions): void;
        addEventListener<K extends keyof DocumentEventMap>(type: K, listener: (this: Document, ev: DocumentEventMap[K]) => any, options?: boolean | AddEventListenerOptions): void;
        addEventListener<K extends keyof HTMLElementEventMap>(type: K, listener: (this: HTMLElement, ev: HTMLElementEventMap[K]) => any, options?: boolean | AddEventListenerOptions): void;
        addEventListener(type: string, listener: EventListenerOrEventListenerObject, options?: boolean | AddEventListenerOptions): void;
        removeEventListener<K extends keyof HTMLKiAlertElementEventMap>(type: K, listener: (this: HTMLKiAlertElement, ev: KiAlertCustomEvent<HTMLKiAlertElementEventMap[K]>) => any, options?: boolean | EventListenerOptions): void;
        removeEventListener<K extends keyof DocumentEventMap>(type: K, listener: (this: Document, ev: DocumentEventMap[K]) => any, options?: boolean | EventListenerOptions): void;
        removeEventListener<K extends keyof HTMLElementEventMap>(type: K, listener: (this: HTMLElement, ev: HTMLElementEventMap[K]) => any, options?: boolean | EventListenerOptions): void;
        removeEventListener(type: string, listener: EventListenerOrEventListenerObject, options?: boolean | EventListenerOptions): void;
    }
~~~~~

## dist/types/components.d.ts: HTMLElementTagNameMap (start)

(lines 12765-12770 of the source file)

~~~~~
    interface HTMLElementTagNameMap {
        "ki-accordion": HTMLKiAccordionElement;
        "ki-ai-label": HTMLKiAiLabelElement;
        "ki-alert": HTMLKiAlertElement;
        "ki-app-shell": HTMLKiAppShellElement;
        "ki-artifact": HTMLKiArtifactElement;
~~~~~

## dist/types/components.d.ts: global block

(lines 9626-9626 of the source file)

~~~~~
declare global {
~~~~~
