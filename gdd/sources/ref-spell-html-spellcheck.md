---
source: https://html.spec.whatwg.org/multipage/interaction.html#spelling-and-grammar-checking
date: 2026-12-08
---
# WHATWG HTML Living Standard: 6.8.5 Spelling and grammar checking (the `spellcheck` attribute, used by WKWebView contenteditable)

Verbatim:
> User agents can support the checking of spelling and grammar of editable text, either in form controls (such as the value of textarea elements), or in elements in an editing host (e.g. using contenteditable).

> If the checking is enabled for a word/sentence/text, the user agent should indicate spelling and grammar errors in that text. User agents should take into account the other semantics given in the document when suggesting spelling and grammar corrections. User agents may use the language of the element to determine what spelling and grammar rules to use, or may use the user's preferred language settings.

> The spellcheck IDL attribute is not affected by user preferences that override the spellcheck content attribute, and therefore might not reflect the actual spellchecking state.

> This specification does not define the user interface for spelling and grammar checkers. A user agent could offer on-demand checking, could perform continuous checking while the checking is enabled, or could use other interfaces.

Observation: the section defines only an on/off attribute; it defines no API for a page to read which words are flagged, to add words, or to choose the dictionary. Language choice is UA-dependent ("may use the language of the element ... or may use the user's preferred language settings").
