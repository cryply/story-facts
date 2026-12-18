# story-facts

Translate English narrative text into machine-readable facts and back, and
check that the meaning survives the round trip.

Narrative text is not a list of true statements. A story has a narrator who
is not the author, characters who speak, and sentences that can be read in
more than one way. story-facts keeps these apart:

- what the narrator asserts is recorded as asserted by the narrator, not as
  plain truth and not as the author's claim;
- what a character says is recorded as a speech event of that character,
  with the content attached to it, never as a fact about the world;
- a sentence with several readings keeps its k best readings, each with its
  own facts, until something (a pronoun, a later sentence, a question)
  decides between them.

The first goal is a round trip: text to facts, facts back to text, the text
parsed again, and the two sets of facts compared. A unit whose facts come
back unchanged has kept its meaning.

Parsing and generation use ACE with the English Resource Grammar (ERG),
both MIT licensed and installed separately. The format is described in
[docs/format.md](docs/format.md).

## License

MIT
