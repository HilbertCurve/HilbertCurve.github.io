+++
title = "json-rs"
summary = "JSON serde engine in Rust."
date = 2025-06-14
tags = ["rust", "parser"]
featured = true
repo = "https://github.com/HilbertCurve/json-rs"
+++

When writing a game engine in Rust, I needed a JSON deserializer to handle glTF
objects. While there are plenty of great projects out there for this kind of
work (especially [`serde`](https://serde.rs)), I wanted to figure it out
myself. I knew that the general structure of a serializer-like thing followed
like this:
- The **lexer** turns a string of characters into a series of tokens, or
  identifiable symbols that abstract on top of raw textual data. This was
  implemented in the code not using regular expressions (as would be sensible
  for this kind of project) but rather with a hand-coded state machine. Now
  that I have more context in compiler design it's really odd to behold.
- These tokens are fed into a **parser** that interprets the tokens as
  something with meaning. Notably, this is not implemented with an abstract
  syntax tree but also incorporates a sequential state machine of sorts. As no
  real computations are present in Vanilla JSON blobs (as far as I know?!) it
  suffices to just deduce from curly braces and brackets which layer of the
  JSON object tree we're in.

Given this information I was able to cobble together a pet project that
converts JSON into Rust data. It's not efficient--and it primarily works only
for parsing valid JSON as opposed to ruling out invalid JSON--but I did it and
that's kinda epic. :D

## Features
- The parser is where the real serialization begins: the inherent data of the
  JSON blob that comes from the tokens is reconstructed in Rust code using
  rudimentary JSON object primitives (made easy with Rust `enum`s as sum data
  types!) and interpreted as a Rust struct.
- A procedural macro can also analyze Rust struct data types and reconstruct
  JSON object primitives on the fly. Of course, this is limited only to
  serializable fields (how could one serialize a reference, for example?)
- Indexing into the JSON objects are much like indexing into a Python
  dictionary, making for an ergonomic serde experience! [^1]
- It's my only Rust project [published to
  crates.io](https://crates.io/crates/json-rs)!


## Snippet

```rust
use std::fs;

fn main() -> json::Result<()> {
    let values: JSONValue = JSONValue::from_str(fs::read("my_file.json"))?;
    let bar: String = values["foo"].cast()?;
    assert_eq!(values["foo"], "bar");
    assert_eq!(values["baz"][2], false);
    assert_eq!(values["nested"]["has_answer"][2], 42);
}
```

[^1]: Citation needed.
