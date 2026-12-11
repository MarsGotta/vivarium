Feature: The local server the agents read the work and leave comments through

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository with no uncommitted changes

  @assumed
  Rule: While a work is open, Vivarium serves MCP over Streamable HTTP on 127.0.0.1 only, on a free port, and refuses with 401 every request that does not carry the bearer token it generated for this run. The port and token stay in memory and go only to agents Vivarium starts

    @brief:tool-server @id:tools-1
    Scenario: The server answers only with the token of this run, which stays in memory
      Given the author opened the work "Tidewater" and part 2 of chapter 5
      When an agent asks the server for its tools without the token, then with a token that is not this run's, then with the token Vivarium handed to the agent in memory
      Then the first two requests are answered with 401 and the third with the list of tools
      And the server listens on 127.0.0.1 and on no other address, on a port the run did not choose
      And while the app runs, no file in the space or the app data folder contains the live bearer token
      And when the app quits the server stops and every file of the space is byte for byte as it was

  @assumed
  Rule: The read tools give back what is saved on disk: the work's branches with their level and their status, a branch's prose as Markdown, and "Dónde estamos"

    @brief:tool-server @id:tools-2
    Scenario: The three read tools answer with the files as they are saved
      Given the author opened the work "Tidewater"
      When an agent lists the branches, reads "branches/ep3-harvest-festival/ch-05-iris/part-2.md" and reads "Dónde estamos"
      Then the list holds every branch of the work with its level and its status as its file records them
      And the prose read is byte for byte the prose of "part-2.md" after its front matter, as saved
      And "Dónde estamos" is byte for byte the prose of "where-we-are.md" after its front matter, as saved
      And no file of the space changed

  @assumed
  Rule: "propose_comment" leaves a comment on a fragment of a branch: Vivarium checks that the quote matches the saved Markdown or the wording shown in the editor, records its placement, appends the comment to the branch's file under ".vivarium/leaves/" through the store, and tells the app, which shows it. The leaves belong to the author and are kept in git and in versions. When a quote disappears the comment is detached and never takes over another occurrence

    @brief:tool-server @id:tools-3
    Scenario: A comment on a fragment of part 2 reaches the app and the branch's leaves file
      Given the author opened the work "Tidewater" and part 2 of chapter 5
      When an agent proposes a comment on "branches/ep3-harvest-festival/ch-05-iris/part-2.md" quoting "Cuando la campana dio las diez" with the label "continuidad", the rationale "En la parte (I) solo Nora conoce la señal." and the proposal "Cuando sonó la campana"
      Then ".vivarium/leaves/branches/ep3-harvest-festival/ch-05-iris/part-2.md.json" holds one comment, of version 1, with that quote, that label, that rationale, that proposal, the status "open", no reason, an empty thread and a date
      And the comment's "prefix" and "suffix" hold up to 32 characters of the prose before and after the quote, and the quote with them is found in the prose exactly once
      And the app shows the comment in its panel, with the label, the quote and the rationale
      And "part-2.md" and every other file outside ".vivarium/" is byte for byte as it was

  @assumed
  Rule: A proposal that names a fragment the branch does not hold, a branch outside the work, or a path with ".." is refused with an error the agent can read, and nothing is written

    @brief:tool-server @id:tools-4
    Scenario: Three proposals that cannot be kept write nothing
      Given the author opened the work "Tidewater"
      When an agent proposes a comment on part 2 quoting "Una frase que no está en la parte", then one on "../../../etc/passwd", then one on "branches/../index.md"
      Then each is refused with an error that says what is wrong, in words the agent can read
      And ".vivarium/leaves/" holds no file for any of them, and every file of the space is byte for byte as it was

  @assumed
  Rule: No tool writes the author's Markdown: the server offers no tool that writes prose, a root or any file other than a branch's comments file

    @brief:tool-server @id:tools-5
    Scenario: The list of tools is the allowlist: four reads and one comment
      Given the author opened the work "Tidewater"
      When an agent asks the server for its tools
      Then the list holds exactly "list_branches", "read_branch", "read_where_we_are", "read_story_state" and "propose_comment"
      And the four reads say they only read, and "propose_comment" is the only tool that is not one of them
      And no tool of the list can write prose, a root or any file other than a branch's comments file

  @assumed
  Rule: Proposals made at the same moment for one branch are all kept

    @brief:tool-server @id:tools-6
    Scenario: Eight comments proposed at once for part 2 are eight comments in its file
      Given the author opened the work "Tidewater"
      When eight agents propose a comment on part 2 at the same moment, each on a different fragment of its prose
      Then "part-2.md.json" under ".vivarium/leaves/" holds the eight comments, each with its own quote
      And "part-2.md" is byte for byte as it was

  @assumed
  Rule: Without a work open, the server is not listening

    @brief:tool-server @id:tools-7
    Scenario: The library is open and no work is
      Given the app was launched on the author space and no work was opened
      Then no port of 127.0.0.1 answers an MCP request
      And every file of the space is byte for byte as it was
