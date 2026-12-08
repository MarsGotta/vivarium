---
source: https://creativecommons.org/licenses/by/4.0/legalcode.en
date: 2026-12-08
---
# Creative Commons Attribution 4.0 International, legal code (license of the Parakeet v3 weights and of its ONNX/Core ML/MLX conversions)

Section 3(a), verbatim:
> Attribution. If You Share the Licensed Material (including in modified form), You must: retain the following if it is supplied by the Licensor with the Licensed Material: identification of the creator(s) of the Licensed Material and any others designated to receive attribution, in any reasonable manner requested by the Licensor (including by pseudonym if designated); a copyright notice; a notice that refers to this Public License; a notice that refers to the disclaimer of warranties; a URI or hyperlink to the Licensed Material to the extent reasonably practicable; indicate if You modified the Licensed Material and retain an indication of any previous modifications; and indicate the Licensed Material is licensed under this Public License, and include the text of, or the URI or hyperlink to, this Public License. You may satisfy the conditions in Section 3(a)(1) in any reasonable manner based on the medium, means, and context in which You Share the Licensed Material. For example, it may be reasonable to satisfy the conditions by providing a URI or hyperlink to a resource that includes the required information.

Also on the page:
> Creative Commons Corporation ("Creative Commons") is not a law firm and does not provide legal services or legal advice.

Reading for Vivarium (proposal, not legal advice): the obligations attach when the app "Shares" the weights. Bundling the model in the app bundle or mirroring it is sharing; having the app download it from the original Hugging Face repo on first use is arguably not, but an attribution notice (creator NVIDIA, link to the model card and to CC BY 4.0, note of conversion e.g. int8/Core ML) in the About/credits screen covers both cases cheaply.
