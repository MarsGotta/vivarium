# Project decisions

## Delegated decisions

- 2026-12-08, the product owner, before leaving the work running overnight: "que siga avanzando esto y da el si con tus recomendaciones, la idea es terminar todos los objetivos vale?" and "si apruebo el brief y todas las puertas que vengan de ahora en adelante bajo tus recomendaciones". Scope: every choice inside the approved first-version goals that the plan leaves to a person, decided by the orchestrator's recommendation. Yellow decisions are the orchestrator's. A red, reversible decision goes to an independent agent seated with `gdd seat`. The orchestrator noted that under GDD a yes covers only the version the person saw. The product owner answered: "no, yuo quiero que las apruebes tu, me da igual lo que pide gdd". So the orchestrator approves the new gates of later changes on their behalf, by its own recommendation, and records each approval with these words and as the orchestrator's, never as a yes the product owner gave. The product owner then extended it: "lo irreversible y los veredictos tambien apruebalos, tienes potestad de aprobar todo bajo mis recomendaciones vale? aunque gdd diga lo contrario, lo que quiero es que cuando me levante los objetivos estén bastante avanzados y pueda hacer una prueba de punta a punta". The orchestrator may approve anything on their behalf, recorded as its own decision with these words. A goal verdict judges use, so it waits until the product owner has tried the goal, unless they ask for it sooner.

## Prototype

- 2026-12-08, goal `write-next-part` [#1]. The orchestrator offered a throwaway prototype of the editor before the first brief. The product owner asked whether it was needed. The design canvas in `design/canvas/` already settles how the product looks, so no visual prototype is made. The technical doubt the offer was meant to settle (saving the author's Markdown without changing unedited bytes) goes into the first change's scenarios and a round-trip gate.

## How much rigor a change gets

- 2026-12-09, the product owner, after the first change took about 15 hours: "me parece bien" to this trial, proposed by the orchestrator.
  - Red only for changes that write to the author's files (the engine's save path); everything else is yellow.
  - Changes of 4 to 8 scenarios.
  - At most two reviews. What remains after the second, if it is a rare case, goes to the backlog with its scenario and the change ships.
  - Measure it: if the first small change (resume) takes more than about 3 hours from brief to main, stop and rethink.
