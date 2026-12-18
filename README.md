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

## Usage

```
cargo build --release
storyfacts units story.txt
storyfacts facts --ace /path/to/ace --grammar /path/to/erg.dat story.txt > story.facts
storyfacts roundtrip --ace /path/to/ace --grammar /path/to/erg.dat story.txt > story.tsv
```

A text is read as paragraphs separated by blank lines, or as one paragraph
per line if it has no blank lines. `units` prints the units (N for
narration, Q for a quote). `facts` writes the story in the format with up
to k readings per unit (`-k`, default 5). `roundtrip` checks every unit:
parse, generate from the first reading the grammar can generate from,
parse the generated text again, compare the facts. It prints one line per
unit (id, kind, SAME/PART/NOGEN/NOREPARSE/NOPARSE, F1, reading used, text,
generated text) and a summary on stderr. Units run in parallel (`--jobs`,
default 10).

### ACE and the ERG

ACE: https://sweaglesw.org/linguistics/ace/ ; the ERG:
https://github.com/delph-in/docs/wiki/ErgTop . Compile the grammar image
with `ace -G erg.dat -g ace/config.tdl` in the ERG source directory.

## License

MIT
