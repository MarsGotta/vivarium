# Contributing

Vivarium is young and has one maintainer. Issues, in English or Spanish, are welcome. For anything larger than a small fix, open an issue before writing the code.

## Report a problem

Say what you did, what you expected and what happened, with the version of Vivarium and of macOS. «Ayuda › Mostrar el registro de errores en el Finder» opens the folder with the app's record of failures. It holds no text of yours, but read it before you attach it.

**Never paste your own unpublished text, keys or passwords in an issue:** the repository is public.

If the problem puts someone's text or keys at risk, do not open a public issue. Use the «Report a vulnerability» button of the repository's Security tab if it is there; if not, open an issue that only asks for a private way to write.

## Propose a change

1. Read [Development](docs/development.md) to run the app on an invented work, and [Architecture](docs/architecture.md) to find where the change goes.
2. Read the rules that never bend in [`gdd/constitution.md`](gdd/constitution.md). The first one is that the author's text is never overwritten.
3. Add a test that fails without your change, and correct any page of [`docs/`](docs/README.md) that it makes untrue.
4. Run `pnpm test` and `pnpm run lint`, and the gates of what you touched. There is no CI, so say in the pull request which ones you ran and what they said.

Code, documents, commits and pull requests are in English, and the app's own words in Spanish. Examples use invented stories.

By contributing you agree that your work is published under the [Apache License 2.0](LICENSE).
