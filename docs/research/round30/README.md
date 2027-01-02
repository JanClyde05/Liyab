# Round 30: what was asked for and what she gave

Liyab IDE | Created by Jan Clyde T. Talosig | 1 and 2 January 2027

The study is [44. What was asked for, and what she gave](../44-what-was-asked-for-and-what-she-gave.md). Here are its files. "By hand" means by the AI assistant that develops Liyab: it wrote the
rules, chose which titles want a program, and graded every answer by reading. No person did.

## What was measured

| File | What it is |
|---|---|
| `strangers-one.tsv` | 113 titles that people wrote, sealed until the program of 1 January 23:42 was frozen, with the grades of three versions |
| `strangers-two.tsv` | 125 more, sealed until the program of 2 January 05:03 was frozen |
| `strangers-three.tsv` | 63 titles from later pages of the same search, fetched on 2 January and sealed until the program of 16:04 was frozen |
| `strangers-open.tsv` | the 240 titles she was taught on. No share of them is a measure of anything new |
| `asked-and-given.png` | the picture of the study: what 100 of the sealed titles got, before the round and after it |

A line of the first three holds the site, the number of the question, its title, a grade for each version, and the title of the last answer.

- **fits:** there is a program, and it does what the title says
- **a piece:** the right part, or a real piece of the task, and not the whole
- **no answer:** another thing, or nothing

The answers of all versions to a title were laid side by side in an order drawn by chance, without the name of the version, and the same answer was graded once. Each list was asked only of versions that did not
know it. What a list showed was learned from afterwards, so none of them may be used again as a sealed one.

## How the titles were chosen

`choose_titles.py` holds the fixed rule, written before any title was read: it asks the public interface of Stack Exchange for titles with a word in them, keeps those that name a thing that acts and say what it
shall do, and drops those with a word of trouble. A digit of the hash of each title puts it into the open half or the sealed one. Which of the kept ones want a program that the library can do was read by title
alone, before any answer was seen.

**Whose titles they are.** They were written by the people who asked on [Arduino Stack Exchange](https://arduino.stackexchange.com), [Stack Overflow](https://stackoverflow.com) and
[Electrical Engineering Stack Exchange](https://electronics.stackexchange.com), and are quoted under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). The two first columns lead to each one:
`arduino` and `37145` is https://arduino.stackexchange.com/q/37145, `stackoverflow` and `46879747` is https://stackoverflow.com/q/46879747, `electronics` stands for the third.
Only titles were fetched, no question and no answer. 128 of them stand in `crates/liyab-core/evaluation/asked-for.tsv`, and some in the tests of `tutor/wishes/`, as examples of what has to work. None was put into the program that people get.

## What can be asked again

| File | What it does |
|---|---|
| [`tools/lia_asked_for.py`](../../../tools/lia_asked_for.py) | asks the 704 requests of `crates/liyab-core/evaluation/asked-for.tsv` in every verification, and fails when one loses its program |
| [`tools/lia_tables.py`](../../../tools/lia_tables.py) | puts 5,403 requests together from things, causes, deeds, times and numbers, and holds what the rules give against a floor for each of the five tables. By itself: `python tools/lia_tables.py CHECKER`, one minute. In a full verification every different program of them is built for three boards as well |
| [`tools/from_chats.py`](../../../tools/from_chats.py) | makes a list of questions from a copy of the chats that somebody saved and handed over, those first that were marked "Not this" |

## Lists that are still sealed

Nobody has read the search word lists eleven `92c357f1a8f3cee9` and seventeen `03c9cb69a3a23d80` of Round 28 (the first 16 digits of the SHA-256 of the list as it was dealt). They are kept for the test of a small
language model.
