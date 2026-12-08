---
source: https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/
date: 2026-12-08
---

# Announcing TypeScript 7.0 (2026-07-08)

Retrieved 2026-12-08 by download of the post through the blog's WordPress JSON endpoint (https://devblogs.microsoft.com/typescript/wp-json/wp/v2/posts/5246) with HTML tags stripped; post date 2026-07-08T07:58:29. Excerpts below are verbatim; only the headings and the line references are added.

## Installing

(lines 15-25 of the source file)

~~~~~

Just as with any other release, TypeScript 7 is available via npm:


npm install -D typescript



That will get you the new tsc executable in your workspace (which you can run via npx tsc).
Of course, a big part of the TypeScript experience is also about editor support.
Your favorite code editor should easily support TypeScript 7 with its new support for the language server protocol (LSP), and its new speed and multithreading improvements.
~~~~~

## Running side-by-side with TypeScript 6.0

(lines 195-236 of the source file)

~~~~~
### Running Side-by-Side with TypeScript 6.0


While TypeScript 7.0 is here, it does not ship with an API.
We expect TypeScript 7.1 to ship with a new (and different) API, but until then we have made it a priority to ensure TypeScript can be run side-by-side with TypeScript 6.0 for utilities that still need some programmatic access to the compiler (such as typescript-eslint).


As part of the 6.0/7.0 transition process, we’ve published a new compatibility package, @typescript/typescript6.
This package provides an executable named tsc6, so that if needed, you can install TypeScript 7.0 (which ships its own tsc binary) side-by-side without naming conflicts.
The new package also re-exports the TypeScript 6.0 API, so that you can use tsc for TypeScript 7, while other tooling can continue to rely on 6.0.


Because some tools like typescript-eslint expect to import from typescript directly via peer dependencies, we recommend achieving this via npm aliases.
You should be able to run the following command


npm install -D typescript@npm:@typescript/typescript6



or modify your package.json as follows:


{
  "devDependencies": {
    "typescript": "npm:@typescript/typescript6@^6.0.2",
  }
}



Note that doing this will leave you only with a tsc6 executable.
To get 7.0’s tsc, you can add another alias for TypeScript 7 and npx tsc will just work with 7.0:


{
  "devDependencies": {
    "@typescript/native": "npm:typescript@^7.0.2",
    "typescript": "npm:@typescript/typescript6@^6.0.2"
  }
}
~~~~~

## TypeScript and embedded languages

(lines 568-582 of the source file)

~~~~~
### TypeScript and Embedded Languages


It’s worth calling out that workflows that use Vue, MDX, Astro, Svelte, and others will likely not yet be able to leverage TypeScript 7.
Similarly, specialized type-checking within templates like Angular will also likely not use TypeScript 7.
This is mainly because TypeScript 7 does not yet expose a stable programmatic API, and so tools (such as Volar) which embed TypeScript into their own compilers and language services can only currently rely on TypeScript 6.0.
We expect this to be a point-in-time issue, as we are committed to providing a solution here.
We will be actively working with the maintainers of these projects to ensure TypeScript 7 supports these workflows.


Until then, we recommend that teams use TypeScript 7 in scenarios where language server plugins are not required.
Projects using Angular can use a combination of TypeScript 7 to get fast project-wide error detection at the CLI with tsc, and TypeScript 6.0 for editor support.
Projects using Vue, MDX, Astro, Svelte, and others will need to continue using TypeScript 6.0 for now.
In VS Code, users can simply run the “Disable TypeScript 7 Language Server” command to revert to TypeScript 6.0.
~~~~~
