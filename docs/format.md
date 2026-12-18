# The story-facts format

A story is stored as a plain text file, one record per line, so that two
versions can be compared with diff. This document describes version 0.1.
Examples use sentences from "The Adventure of the Speckled Band" by Arthur
Conan Doyle, which is in the public domain.

## Overview

The text is cut into units. A unit is either narration (words of the
narrator) or a quote (words of a character). Each unit keeps its source
text and its k best readings. A reading is a set of facts: the predicates
and arguments of one analysis of the unit.

Nothing in a unit is stored as true. Every unit has a voice, the one who
says it: the narrator for narration, a character for a quote. Whether the
reader may take what a voice says as true about the story world is a
separate decision, made by a policy outside the format (for example: trust
the narrator, do not trust a character who is lying).

```
storyfacts 0.1
doc speckled-band
voice n narrator person=first
entity c1 "Sherlock Holmes"
entity c2 "Helen Stoner"
entity n "Watson"
```

## Records

Each line starts with a keyword. Indented lines belong to the record above.

| keyword  | meaning |
|----------|---------|
| storyfacts | format version |
| doc      | name of the document |
| voice    | a narrator: id, `narrator`, grammatical person |
| entity   | a person or thing that units refer to, with a display name |
| unit     | a unit: id, kind (`narration` or `quote`), attributes |
| text     | the source text of the unit |
| reading  | one reading of the unit: id and rank among the parser's k best (1 is the best) |
| fact     | one fact of the reading (see below) |
| link     | the reading's variable refers to a document entity |
| chosen   | the reading picked for the unit, and what picked it |

## Facts

A fact is a predicate with its arguments, taken from the Minimal Recursion
Semantics (MRS) that the ERG produces. Variables are local to a reading:
`x` for things, `e` for events and states, `u` for another unit.

```
fact e2 _say_v_to ARG1=x3 ARG2=u24
fact x3 named CARG="Holmes"
```

The first field is the variable the predicate introduces (its ARG0), then
the predicate name, then the other arguments. Quantifiers are kept as
facts of their own (`fact x8 _the_q`), since "a man" and "the man" differ
in meaning. Scope (the handle constraints of the MRS) is not kept in
version 0.1.

## Narration and the narrator

The narrator is a voice, not the author. Doyle wrote the story; Watson
tells it. A narration unit has `by=` the narrator, and the first person
pronoun in it refers to the narrator:

```
unit u7 narration by=n
text I rapidly threw on my clothes.
reading u7.1 rank=1
  fact x3 pron
  fact e2 _throw_v_on ARG1=x3 ARG2=x8
  fact x8 _clothes_n_1
  fact x10 pron
  fact e11 poss ARG1=x8 ARG2=x10
  link x3 n
  link x10 n
```

What this records: the narrator n says that n threw on n's clothes. A
story with an omniscient narrator has `voice n narrator person=third`, and
its `I` appears only inside quotes.

## Dialogue

A quote is the content of a speech event, not a fact. The quote unit has
`by=` the speaker and `frame=` the narration unit that reports it. The
frame contains the speech event, with the quote unit as its content:

```
unit u24 quote by=c1 to=c2 frame=u25
text Good-morning, madam.
reading u24.1 rank=2
  fact i6 greet CARG="good_morning"
  fact x9 named CARG="Madam"
  link x9 c2

unit u25 narration by=n
text Holmes said cheerily.
reading u25.1 rank=1
  fact x3 named CARG="Holmes"
  fact e2 _say_v_to ARG1=x3 ARG2=u24
  fact e10 _cheerily_a_1 ARG1=e2
  link x3 c1
```

Read together: the narrator says that Holmes said u24 cheerily; u24 is
what Holmes says, addressed to Helen Stoner. A claim inside u24 (for
example "It is fear, Mr. Holmes") is a claim of the speaker and does not
become a fact about the story world by being quoted.

The text "Good-morning, madam," said Holmes cheerily. is one sentence in
the book and two units here. The cut is made before parsing: the grammar
has no rule for a quote inside its frame, and the cut is the structure the
format needs anyway.

A quote whose paragraph names no speaker has `by=?`; one whose frame names
a pronoun has `by=? who="she"`, left for the pronoun resolver.

A quote inside a quote is a unit with `frame=` the outer quote, so the
chain of who said that who said is kept (not produced yet).

## Readings

A unit keeps up to k readings, best first. Readings that differ only in
bracketing with no change of meaning are not kept; the ones kept differ in
facts. The rank is the place of the reading in the parser's list, so it can
skip numbers where a reading was dropped as a duplicate. The classic case:

```
unit u90 narration by=n
text I saw the man with the telescope.
reading u90.1 rank=1
  fact e2 _see_v_1 ARG1=x3 ARG2=x8
  fact x8 _man_n_1
  fact e13 _with_p ARG1=e2 ARG2=x14
  fact x14 _telescope_n_1
reading u90.2 rank=2
  fact e2 _see_v_1 ARG1=x3 ARG2=x8
  fact x8 _man_n_1
  fact e13 _with_p ARG1=x8 ARG2=x14
  fact x14 _telescope_n_1
```

In u90.1 the seeing is done with the telescope, in u90.2 the man has it
(quantifier and pronoun facts left out for brevity). Nothing in the unit
decides; a later unit may:

```
chosen u90 u90.2 by=pronoun:u91 "He was holding it upside down."
```

`chosen` names the reading and the evidence. Without a `chosen` line all
readings stay open, and a question about the unit is answered for each.

## Round trip

The meaning check runs on each unit:

1. Parse the text, take the first of its k best readings that the grammar
   can generate text from.
2. Generate text from that reading.
3. Parse each generated text, again with k readings.
4. Compare the facts of the reading from step 1 with each reading from
   step 3, as multisets of (predicate), (predicate, CARG, value) and
   (predicate, role, predicate of the argument). The best F1 counts.

A unit whose F1 is 1.0 has kept its meaning: the generated sentence may
differ in wording ("It was from her that I had your address" can come back
as "From her, it was that I had your address") but not in facts. Words the
grammar does not know are replaced before generation by a known word of
the same part of speech, in both sets of facts.
