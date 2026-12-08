---
source: https://developer.apple.com/documentation/appkit/nsspellchecker
date: 2026-12-08
---
# Apple developer documentation: NSSpellChecker (AppKit)

Read on 2026-12-08 through the documentation JSON endpoints for appkit/nsspellchecker and the pages for learnWord(_:), ignoreWord(_:inSpellDocumentWithTag:), availableLanguages, checkSpelling(of:startingAt:language:wrap:inSpellDocumentWithTag:wordCount:), requestChecking(of:range:types:options:inSpellDocumentWithTag:completionHandler:).

## Class
- Abstract: "An interface to the Cocoa spell-checking service."
- Overview (verbatim): "To handle all its spell checking, an app needs only one instance of NSSpellChecker, known as the spell checker. Using the spell checker you manage the Spelling panel, in which the user can specify decisions about words that are suspect. The spell checker also offers the ability to provide word completions to augment the text completion system."
- `shared`: "Returns the NSSpellChecker (one per application)."

## Methods (verbatim abstracts / discussion)
- `availableLanguages` (macOS 10.5+): "An array containing all the available spell checking languages. The languages are ordered in the user's preferred order as set in the system preferences." / "If automaticallyIdentifiesLanguages is true, then text checking will automatically use this method as appropriate; otherwise, it will use the language set by setLanguage(_:)."
- `checkSpelling(of:startingAt:language:wrap:inSpellDocumentWithTag:wordCount:) -> NSRange`: "The range of the first misspelled word and optionally (and by reference) the count of words spellchecked in the string in wordCount."
- `requestChecking(of:range:types:options:inSpellDocumentWithTag:completionHandler:) -> Int` (macOS 10.6+): "Requests that the string be checked in the background." / "The return value is a monotonically increasing sequence number that can be used to keep track of requests in flight."
- `check(_:range:types:options:inSpellDocumentWithTag:orthography:wordCount:)`: "Requests unified text checking for the given range of the given string."
- `guesses(forWordRange:in:language:inSpellDocumentWithTag:)`: "Returns an array of possible substitutions for the specified string."
- `learnWord(_:)`: "Adds the word to the spell checker dictionary." (The page does not say which dictionary file, nor whether it is shared with other apps.)
- `unlearnWord(_:)`, `hasLearnedWord(_:)`.
- `ignoreWord(_:inSpellDocumentWithTag:)`: "Instructs the spell checker to ignore all future occurrences of wordToIgnore in the document identified by tag."
- `setIgnoredWords(_:inSpellDocumentWithTag:)`, `ignoredWords(inSpellDocumentWithTag:)`, `uniqueSpellDocumentTag()`: "Returns a guaranteed unique tag to use as the spell-document tag for a document."
- `setLanguage(_:)`, `language()`, `automaticallyIdentifiesLanguages`, `userPreferredLanguages`.

## Not in the docs read
- The exact list of languages shipped with macOS (must be read at runtime from `availableLanguages`).
- Where `learnWord` persists words. Common knowledge (unverified here): a per-user list under ~/Library/Spelling shared by all Cocoa apps.
