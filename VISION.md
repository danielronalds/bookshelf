# `bookshelf`

## Overview

The idea for `bookshelf` is inspired from Plain Text Accounting, essentially I want a plan text "ledger" of all my books I've read and want to read, and then be able to query that data.

## Problem Statement

I read. A lot. In fact I did a challenge this year that was reading 52 books in one year (one a week), and I completed it halfway through september. I've been using a Google Keep note to keep track of my reading list, however I have a few issues with it:

- It's really hard to see what I've read so far, it's not in order
- I can't see if I've read something very easily. I want to keep a "reading ledger" of titles for multiple years.
- I can't add anything to a book I've read other than the date I finished it
- I can't filter/sort/curate my to read list very easily, I get reluctant to put more on it

However, it is great being able to see my list and modify it from anywhere, that's great for quickly adding a book to my reading list.

## Solution Overview

### Bookshelf File

Pretty much stealing the idea from plain text accounting, `bookshelf` is going to be a cli program that interprets a plain text "ledger" append only file that is a reading list. My initial idea is that there is going to be the following types of entries:

- `Add` to add a book to the to be read list. `by` should come after the title and accepts one or more comma-separated, quoted author names. `to` is an optional modifier to add a category to "shelve" the book into, this defaults to `unknown`
- `Start` to mark an existing book as being read
- `Read` to mark a book as read. the book could be started, or it could just be on the to be read list
- `Remove` to remove a book that hasn't been read from the list
- `DNF` to mark a book that as being read as not finished. It no longer shows on the reading list

Optional notes for each entry are written as indented (tab or spaces) text underneath the entry title

Lines beginning with `#` are comments, and should be completely ignored.

**Adding, starting, and finishing a book**

```exampleformat
2026-09-23 Add "Dungeon Crawler Carl: The Butcher's Masquerade" by "Matt Dinniman" to Fiction:SciFi
	Continuing on with the series

2026-09-24 Start "Dungeon Crawler Carl: The Butcher's Masquerade"

# I'm thinking that a book can be marked read without being marked as started
2026-09-25 Read "Dungeon Crawler Carl: The Butcher's Masquerade"
	Fantasic read, very entertaining. Katie no!!
```

**Adding a book with multiple authors**

```exampleformat
1990-05-01 Add "Good Omens" by "Terry Pratchett", "Neil Gaiman" to Fiction:Fantasy
```

**DNFing a book**

```exampleformat
# to is optional, it defaults to `unknown`
2026-09-23 Add "Dungeon Crawler Carl: The Butcher's Masquerade" by "Matt Dinniman"
	Continuing on with the series

2026-09-24 Start "Dungeon Crawler Carl: The Butcher's Masquerade"

# I'm thinking that a book can be marked read without being marked as started
2026-09-25 DNF "Dungeon Crawler Carl: The Butcher's Masquerade"
	Couldn't get through it, why is there a talking cat
```

**Removing a book**

```exampleformat
2026-09-23 Add "Dungeon Crawler Carl: The Butcher's Masquerade" by "Matt Dinniman"
	Continuing on with the series

2026-09-24 Remove "Dungeon Crawler Carl: The Butcher's Masquerade"
	I don't want to continue this series. Theres a talking cat FFS!
```

### Querying the Bookshelf file

Similar to what `hledger` offers for personal finance, I want to be able to ask questions about my reading habits. For example:

- What have I read in 2026?
- What unread books are on Fiction:SciFi (including any nested categories)?
- What books am I currently reading?

All of these questions can be answered by a `list` command, with various arguments. I'm thinking the arguments are:

- `--status` filtering for books with the given status. Will be comma seperated values. Possible values are:
	- `read`
	- `unread`
	- `started`
	- `dnf`
- `--since` & `--until` for setting a date period to get data since. This will be useful for answering questions like what books got read in a month. Ommiting either one or both will just result in an uncapped window. e.g. only putting `--until` will include data up to that date.
- `--author` filters by one or more comma-separated author names. A book matches if any of its authors is among the given names.
- `--category` for filtering down to a specific category. Searching for `Fiction` will include `Fiction` and all subcategories
- `<search query>` positional argument, that allows filtering down the results to to titles that match the search query.

It's important to note that this query will always capture the current state of the world, so you can't use the `--since` or `--until` flags to find out what you *were* reading in a month. Further, the date range filters by the event that established the book's current status. 

How these flags work together can be seen in the example below:

**What have I read in 2026?**

```console
$ bookshelf list --status=read --since=2026-01-01 --until=2026-12-31
```

**What unread books sci-fi books are on my list?**

```console
$ bookshelf list --status=unread --category=Fiction:SciFi
```

**What book/s am I currently reading?**

```console
$ bookshelf list --status=started
```

**What did I read last month?**

```console
$ bookshelf list --status=read --since=2026-08-01 --until=2026-08-31
```

**What sci-fi books have I read?**

```console
$ bookshelf list --status=read --category=Fiction:SciFi
```

**What books are on my shelf by Matt Dinniman**

```console
$ bookshelf list --author="Matt Dinniman"
```

**What books are on my shelf by Terry Pratchett or Neil Gaiman?**

```console
$ bookshelf list --author="Terry Pratchett,Neil Gaiman"
```

**What Star Wars books have I read?**

```console
$ bookshelf list --status=read "star wars"
```

**What books did I DNF in 2026?**

```console
$ bookshelf list --status=dnf --since=2026-01-01 --until=2026-12-31
```

### `check` command

This will just be a simple command that allows a user to check that their `.bookshelf` file is valid. Essentially it'll load and parse the file, and return any errors if parsing fails

## Technical Approach

### Language choice: Rust

I uhmed and ahhed about the language choice for this project, between golang or rust, however ultimately I decided to go with rust. The principal reason is below:

```rust
struct Entry {
    date: NaiveDate,
    notes: Option<String>,
    event: Event,
}

enum Event {
    Add { title: String, authors: Vec<String>, category: String },
    Start { title: String },
    Read { title: String },
    Remove { title: String },
    Dnf { title: String },
}
```

With how Rust types work, I think parsing, which is the principal problem with this project, will come a lot more naturally. Each entry type can carry the exact data it needs, and we can follow the principal of parse don't validate.

### Distribution: Homebrew

Same as [WADE](https://www.github.com/danielronalds/wade), this project will be distributed via homebrew. A github action will build platform specific binaries, which homebrew will fetch and install.