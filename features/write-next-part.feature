Feature: Writing Tidewater's next part

  Rule: The author's next part is saved as Markdown in their own folder

    @brief:write-next-part @id:next-part-1
    Scenario: Saving a new part adds a Markdown file to the author's folder
      Given the author's folder "~/Writing/Tidewater" holds "part-01.md" and "part-02.md"
      And Tidewater is open in Vivarium from that folder
      And the author has started a new part and typed "The tide came in at dawn."
      When the author saves the part
      Then "~/Writing/Tidewater" holds a third Markdown file containing "The tide came in at dawn."
      And "part-01.md" and "part-02.md" are byte for byte as they were

  @assumed
  Rule: The author opens Tidewater by choosing its folder, and Vivarium lists the Markdown parts already there in number order

    @brief:write-next-part @id:next-part-2
    Scenario: Opening the folder lists only its parts
      Given the author's folder "~/Writing/Tidewater" holds "part-02.md", "part-01.md" and "notes.txt"
      And Vivarium has no book open
      When the author opens the folder "~/Writing/Tidewater" in Vivarium
      Then Vivarium lists Tidewater's parts as "part-01" then "part-02"
      And "notes.txt" is not in the list

  @assumed
  Rule: A new part is saved as "part-<number>.md", its number one more than the highest part number in the folder, written with at least two digits

    @brief:write-next-part @id:next-part-3
    Scenario: A gap in the numbering never reuses a number
      Given the author's folder "~/Writing/Tidewater" holds "part-01.md", "part-02.md" and "part-04.md"
      And Tidewater is open in Vivarium from that folder
      And the author has started a new part and typed "The tide came in at dawn."
      When the author saves the part
      Then the folder holds "part-05.md" containing "The tide came in at dawn."
      And "part-04.md" is byte for byte as it was
      And Vivarium lists "part-05" last among Tidewater's parts

  @assumed
  Rule: The file holds exactly what the author typed, with nothing added

    @brief:write-next-part @id:next-part-4
    Scenario: Markdown the author typed is kept as written
      Given the author's folder "~/Writing/Tidewater" holds "part-01.md" and "part-02.md"
      And Tidewater is open in Vivarium from that folder
      And the author has started a new part and typed "# Part Three" on line 1, nothing on line 2 and "The *tide* came in at dawn." on line 3
      When the author saves the part
      Then "part-03.md" holds those three lines and no other line, title, date or front matter

  @assumed
  Rule: Saving the same part again updates its file instead of adding another

    @brief:write-next-part @id:next-part-5
    Scenario: A second save rewrites the part's own file
      Given the author's folder "~/Writing/Tidewater" holds "part-01.md", "part-02.md" and "part-03.md", saved from Vivarium with "The tide came in at dawn."
      And the author has added the line "Gulls followed the boats." to part 3 in Vivarium
      When the author saves the part
      Then "part-03.md" holds "The tide came in at dawn." followed by "Gulls followed the boats."
      And the folder holds exactly three Markdown files

  @assumed
  Rule: When the folder cannot be written, Vivarium tells the author the part was not saved and keeps their text

    @brief:write-next-part @id:next-part-6
    Scenario: A read-only folder leaves the text in Vivarium
      Given the author's folder "~/Writing/Tidewater" holds "part-01.md" and "part-02.md"
      And Tidewater is open in Vivarium from that folder
      And the folder has since been made read-only
      And the author has started a new part and typed "The tide came in at dawn."
      When the author saves the part
      Then Vivarium shows that the part was not saved to "~/Writing/Tidewater"
      And the new part still shows "The tide came in at dawn." in Vivarium
      And the folder still holds only "part-01.md" and "part-02.md"
