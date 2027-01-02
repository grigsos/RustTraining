"""Turns the result of an exercise check into a hint that fits the mistake. Used by tools/play.py.

It explains what went wrong and which way to look. It never shows the answer.
"""

import json
import re
from typing import Any, NamedTuple


class Mistake(NamedTuple):
    pattern: str  # searched in the compiler's message, notes included
    hint: str  # {1}, {2}: the groups of the pattern
    chapter: str = ""


# For each error code the first pattern that fits wins.
COMPILER: dict[str, list[Mistake]] = {
    "E0382": [
        Mistake(r"`(\w+)` moved due to this (?:implicit call to `\.into_iter\(\)`|method call)",
                "`{1}` was used up by a loop or a method that takes ownership, and you use it again afterwards. "
                "If you only want to look at the items, borrow: `&{1}` or `.iter()`.", "ch06"),
        Mistake(r"(?:borrow|use) of (?:partially )?moved value: `([^`]+)`",
                "You gave `{1}` away and then used it again. In Rust a value has one owner. "
                "Does the first user need to own it, or can you lend it with `&`? If both need their own, `.clone()` one.", "ch06"),
    ],
    "E0499": [Mistake(r"cannot borrow `([^`]+)`",
                      "Two `&mut` borrows of `{1}` are alive at the same time. Finish with the first before you start the second.", "ch06")],
    "E0502": [Mistake(r"cannot borrow `([^`]+)`",
                      "You change `{1}` while something still looks at it. Finish using the reference first, or copy out what you need.", "ch06")],
    "E0505": [Mistake(r"cannot move out of `([^`]+)`",
                      "You give `{1}` away while a reference to it is still in use. Move it later, or clone it.", "ch06")],
    "E0506": [Mistake(r"cannot assign to `([^`]+)`",
                      "You assign to `{1}` while it is borrowed. Finish using the reference first.", "ch06")],
    "E0507": [Mistake(r"cannot move out of (.+?)(?: which|\n|$)",
                      "You only borrowed this, so you cannot take the value out of it. Use a reference, or `.clone()` the part you need.", "ch06")],
    "E0515": [Mistake(r"", "You return a reference to something that disappears when the function ends. "
                           "Return the value itself (for example a `String` instead of a `&str`).", "ch06")],
    "E0597": [Mistake(r"`([^`]+)` does not live long enough",
                      "`{1}` is dropped at the end of its block, but a reference to it is used later. Create it in the outer block.", "ch06")],
    "E0716": [Mistake(r"", "A temporary value is dropped at the end of the line, while you still hold a reference to it. "
                           "Give it a name with `let` first.", "ch06")],
    "E0373": [Mistake(r"", "The closure or thread may outlive the variables it borrows. Put `move` in front of the `|...|`.", "ch17")],
    "E0106": [Mistake(r"", "The compiler does not know where this reference comes from. "
                           "Return an owned value, or name the lifetime: `<'a>`.", "ch06")],
    "E0384": [Mistake(r"cannot assign (?:twice )?to immutable (?:variable|argument) `([^`]+)`",
                      "`{1}` cannot change, because variables are fixed by default. Write `mut` in front of its name.", "ch03")],
    "E0596": [
        Mistake(r"cannot borrow `([^`]+)` as mutable, as it is not declared as mutable",
                "You change `{1}`, but it is not marked as changeable. Write `mut` where it is declared.", "ch03"),
        Mistake(r"", "You try to change something through a plain `&`. You need a `&mut` here.", "ch06"),
    ],
    "E0594": [Mistake(r"", "You try to change something that is not marked as changeable. "
                           "Look for a missing `mut`, or a `&` that should be `&mut`.", "ch06")],
    "E0308": [
        Mistake(r"remove this semicolon", "The `;` at the end of the last line throws its value away.", "ch05"),
        Mistake(r"implicitly returns `\(\)`", "This function promises a result, but it ends without giving one.", "ch05"),
        Mistake(r"expected `\(\)`", "There is a value here that nobody uses. Is a `;` missing, or the `-> type` in the first line?", "ch05"),
        Mistake(r"expected `String`, found `&(?:'static )?str`",
                "This is a borrowed text (`&str`), and an owned `String` is needed. Add `.to_string()`.", "ch04"),
        Mistake(r"expected `&str`, found `String`", "This is an owned `String`, and a borrowed `&str` is needed. Put `&` in front.", "ch04"),
        Mistake(r"expected `Option<", "The function promises an `Option`. Wrap your value: `Some(value)`.", "ch08"),
        Mistake(r"expected `Result<", "The function promises a `Result`. Wrap your value: `Ok(value)` or `Err(problem)`.", "ch10"),
        Mistake(r"expected `[^`]+`, found `Option<",
                "You have an `Option`: maybe a value, maybe nothing. Decide what to do with `None`, "
                "for example with `match` or `.unwrap_or(...)`.", "ch08"),
        Mistake(r"expected `[^`]+`, found `Result<",
                "You have a `Result`: a value or an error. Pass the error on with `?`, or handle both with `match`.", "ch10"),
        Mistake(r"expected `(&[^`]+)`, found `[^&`][^`]*`", "A reference (`{1}`) is needed. Lend the value with `&`.", "ch06"),
        Mistake(r"expected `([^&`][^`]*)`, found `&",
                "You have a reference, and the value itself is needed. For numbers put `*` in front; for bigger things use `.clone()`.", "ch06"),
        Mistake(r"expected `([iuf]\d+|usize|isize)`, found `([iuf]\d+|usize|isize)`",
                "Rust never converts between number types by itself. You have `{2}` and need `{1}`: convert with `as {1}` or `{1}::from(...)`.", "ch03"),
        Mistake(r"expected `([^`]+)`, found `([^`]+)`", "The types do not match: `{1}` is needed here, and you have `{2}`.", "ch03"),
    ],
    "E0277": [
        Mistake(r"the type `.*` cannot be indexed by `([^`]+)`",
                "Positions in a list or text are `usize`, and yours is `{1}`. Convert it with `as usize`.", "ch09"),
        Mistake(r"`\?` operator can only be used", "`?` passes an error on to the caller, so the function itself must return a `Result` or an `Option`.", "ch10"),
        Mistake(r"`\?` couldn't convert the error", "`?` wants to turn this error into your error type and does not know how. "
                "Use `.map_err(...)`, or write `impl From<...>` for your error.", "ch10"),
        Mistake(r"cannot (?:add|subtract|multiply|divide|calculate).* `([^`]+)` (?:to|from|by|and) `([^`]+)`",
                "Both sides of a calculation must have the same type, and here you mix `{1}` and `{2}`. Convert one of them.", "ch03"),
        Mistake(r"can't compare `([^`]+)` with `([^`]+)`",
                "You compare a `{1}` with a `{2}`. Often one side is a reference: add `&` or `*`.", "ch06"),
        Mistake(r"`([^`]+)` is not an iterator", "You cannot loop over `{1}` directly. Try `.iter()`, or a range like `0..n`.", "ch14"),
        Mistake(r"cannot be sent between threads safely", "This type may not travel to another thread. `Arc` is the version of `Rc` that may.", "ch17"),
        Mistake(r"`([^`]+)` doesn't implement `(?:std::fmt::)?Display`",
                "`{{}}` does not know how to print `{1}`. Print it with `{{:?}}`, or write `impl Display` for it.", "ch12"),
        Mistake(r"`([^`]+)` doesn't implement `(?:std::fmt::)?Debug`", "To print `{1}` with `{{:?}}`, write `#[derive(Debug)]` above it.", "ch07"),
        Mistake(r"the trait bound `([^`:]+): ([^`]+)` is not satisfied",
                "This place needs a type that can do `{2}`, and `{1}` cannot. Add it with `derive` or `impl`, or use another type.", "ch12"),
        Mistake(r"the size for values of type `([^`]+)` cannot be known", "`{1}` has no fixed size. Use a reference, `&{1}`, or an owned type like `String` or `Vec`.", "ch12"),
    ],
    "E0369": [
        Mistake(r"cannot add `[^`]*` to `&(?:'\w+ )?str`", "Two `&str` cannot be added with `+`. Use `format!(\"{{a}}{{b}}\")`.", "ch04"),
        Mistake(r"binary operation `==` cannot be applied", "Rust does not know how to compare these. Write `#[derive(PartialEq)]` above the type.", "ch07"),
        Mistake(r"", "This type does not know this operator. For a generic `T`, say what it can do: `T: PartialOrd`, for example.", "ch12"),
    ],
    "E0599": [
        Mistake(r"no method named `(\w+)` found for enum `Option", "`{1}` belongs to the value *inside* the `Option`. Take it out first: `match`, `if let` or `.map(...)`.", "ch08"),
        Mistake(r"no method named `(\w+)` found for enum `(?:std::result::)?Result", "`{1}` belongs to the value *inside* the `Result`. Use `?` or `match` first.", "ch10"),
        Mistake(r"no method named `len` found for .*(?:Chars|Iter|Map|Filter)", "An iterator has no `len()`. Count its items with `.count()`.", "ch14"),
        Mistake(r"`([^`]+)` is not an iterator|no method named `(?:map|filter|enumerate|zip|sum|fold)` found",
                "`map`, `filter` and the others work on an iterator. Call `.iter()` on the list first.", "ch14"),
        Mistake(r"no method named `append`|no method named `add`", "Rust uses other names here: a `Vec` has `push`, a set or map has `insert`.", "ch09"),
        Mistake(r"no variant(?: or associated item)?.* named `(\w+)`", "The enum has no variant `{1}`. Check the spelling in its definition.", "ch08"),
        Mistake(r"no (?:method|function|associated function)[^`]*`(\w+)`", "This type has no `{1}`. Check the name, and which type you have at this point: "
                "Python's names are often a little different in Rust.", "ch12"),
    ],
    "E0425": [Mistake(r"cannot find (?:value|function)[^`]*`([^`]+)`",
                      "Rust does not know `{1}` here. Is it spelled the same, and was it created inside another `{{ }}` block?", "ch03")],
    "E0432": [Mistake(r"", "Rust cannot find what you import. Check the path in the `use` line.", "ch11")],
    "E0433": [Mistake(r"`?(\w+)`?", "A name is missing. Types like `HashMap` need a `use std::collections::HashMap;` at the top.", "ch11")],
    "E0412": [Mistake(r"cannot find type `([^`]+)`", "Rust does not know the type `{1}`. Check the spelling, or add the `use` line.", "ch11")],
    "E0603": [Mistake(r"`([^`]+)` is private", "`{1}` is private: only its own module may use it. Write `pub` in front of it.", "ch11")],
    "E0616": [Mistake(r"field `([^`]+)`", "The field `{1}` is private. Write `pub` in front of it, or add a method that returns it.", "ch11")],
    "E0004": [Mistake(r"patterns? (.+?) not covered", "Your `match` forgets a case: {1}. Every possibility needs an arm; `_` catches the rest.", "ch08")],
    "E0023": [Mistake(r"", "The pattern has a different number of fields than the variant. Compare it with the enum's definition.", "ch08")],
    "E0026": [Mistake(r"", "The pattern names a field that does not exist. Compare it with the definition.", "ch08")],
    "E0027": [Mistake(r"", "The pattern leaves out a field. Name it, or end the pattern with `..`.", "ch08")],
    "E0063": [Mistake(r"missing (?:structure )?fields? (.+?) in", "You build a struct but leave out {1}. Rust wants every field.", "ch07")],
    "E0560": [Mistake(r"", "The struct has no field with that name. Check its definition.", "ch07")],
    "E0609": [Mistake(r"no field `([^`]+)`", "There is no field `{1}` on this type. A method needs `()` behind it.", "ch07")],
    "E0061": [Mistake(r"", "The number of arguments is different from the function's definition.", "ch05")],
    "E0046": [Mistake(r"missing: (.+)", "The trait asks for {1}, and your `impl` does not have it yet.", "ch12")],
    "E0282": [Mistake(r"", "The compiler cannot guess the type. Tell it: `let x: Vec<_> = ...`, or `.collect::<Vec<_>>()`.", "ch14")],
    "E0283": [Mistake(r"", "More than one type fits here. Write down which one you want: `let x: i32 = ...`.", "ch14")],
    "E0600": [Mistake(r"", "This operator does not work on this type. `not x` is `!x` in Rust, and `x` must be a `bool`.", "ch05")],
    "E0604": [Mistake(r"", "Only a `u8` can become a `char` with `as`. Try `char::from_digit` or `char::from`.", "ch03")],
    "E0605": [Mistake(r"", "`as` only converts between simple types such as numbers. Use `.parse()`, `.to_string()` or `From`.", "ch13")],
    "E0608": [Mistake(r"", "This type cannot be indexed with `[ ]`. For text, use `.chars().nth(i)`.", "ch04")],
    "E0614": [Mistake(r"", "There is a `*` too many: this is already the value, not a reference.", "ch06")],
    "E0618": [Mistake(r"", "You call something with `( )` that is not a function. Did you forget an operator or a comma?", "ch05")],
    "E0133": [Mistake(r"", "This call is only allowed inside `unsafe {{ }}`. Say in a `// SAFETY:` comment why it is fine.", "ch19")],
}
NO_CODE = [  # typing errors have no code
    Mistake(r"expected `;`", "A `;` is probably missing at the end of the line above.", "ch03"),
    Mistake(r"unclosed delimiter|mismatched closing delimiter|unexpected closing delimiter|expected one of .*`\)`",
            "Your brackets do not match. Count the `{{ }}`, `( )` and `[ ]` around this line.", "ch05"),
    Mistake(r"character literal may only contain one codepoint", "Text goes in double quotes `\"...\"`. Single quotes are for one character.", "ch04"),
    Mistake(r"`\.\.\.` syntax|`and` is not|`or` is not|`&&`|`\|\|`", "Rust writes `&&` for `and`, `||` for `or`, and `!` for `not`.", "ch05"),
    Mistake(r"cannot find macro `([^`]+)`", "There is no macro `{1}!`. Check its name.", "ch02"),
    Mistake(r"overflow", "The number does not fit in its type. Choose a bigger one, or use `checked_add` and friends.", "ch03"),
    Mistake(r"positional argument|format argument", "The number of `{{}}` and the number of values behind the text are different.", "ch04"),
]
PANICS = [
    Mistake(r"attempt to subtract with overflow", "A number became smaller than its type allows. `u32` and `usize` cannot go below 0: compare first, or use `checked_sub`.", "ch03"),
    Mistake(r"attempt to (?:add|multiply) with overflow", "The number got too big for its type. Use a bigger type, or `checked_add` / `checked_mul`.", "ch03"),
    Mistake(r"attempt to (?:divide by zero|calculate the remainder with a divisor of zero)", "You divide by zero. Check for it before you divide.", "ch10"),
    Mistake(r"index out of bounds: the len is (\d+) but the index is (\d+)", "You ask for position {2} in a list of {1}. Remember the empty list, and that counting starts at 0. `.get(i)` gives an `Option`.", "ch09"),
    Mistake(r"byte index \d+ is not a char boundary|is not a char boundary", "You cut a text in the middle of a character: `é` takes two bytes. Work with `.chars()` instead.", "ch04"),
    Mistake(r"called `Option::unwrap\(\)` on a `None` value", "You called `.unwrap()` and there was nothing inside. What should happen in that case?", "ch08"),
    Mistake(r"called `Result::unwrap\(\)` on an `Err` value: (.+)", "You called `.unwrap()` on an error: `{1}`. Pass it on with `?`, or handle it.", "ch10"),
    Mistake(r"already (?:mutably )?borrowed|BorrowMutError|BorrowError", "Two borrows of one `RefCell` are alive at once. Keep each `.borrow_mut()` as short as possible.", "ch15"),
]


NO_IDEA = "Read the compiler's message above. If that is not enough, open its suggestion."


def find(mistakes: list[Mistake], text: str) -> tuple[str, str] | None:
    """The (hint, chapter) of the first mistake whose pattern is in the text."""
    for mistake in mistakes:
        hit = re.search(mistake.pattern, text)
        if hit:
            return mistake.hint.format(hit[0], *(group or "it" for group in hit.groups())), mistake.chapter
    return None


def explain_error(message: dict, exercise: str) -> dict[str, Any]:
    """One error from `cargo --message-format=json`."""
    own = exercise if exercise.endswith(".rs") else f"src/{exercise}.rs"
    spans = message["spans"]
    main = next((s for s in spans if s["is_primary"]), None)
    text = "\n".join(
        [message["message"], *(s["label"] or "" for s in spans), *(c["message"] for c in message["children"])]
    )
    code = (message["code"] or {}).get("code", "")
    found = find(COMPILER.get(code, []) if code else NO_CODE, text)
    if main and not main["file_name"].endswith(own):
        found = (
            ("Your code itself may be fine, but the tests use it in another way. "
             "Did a name, a parameter or a return type change? Compare it with the task."), "")
    # The suggestion is often the answer, so the page shows it only when asked.
    text_part, mark, rest = re.split(r"^(\s*(?:= )?help: )", message["rendered"] + "\nhelp: ", maxsplit=1, flags=re.MULTILINE)
    help_part = (mark + rest).removesuffix("\nhelp: ") if rest else ""
    hint, chapter = found or (NO_IDEA, "")
    return {
        "code": code, "hint": hint, "chapter": chapter, "message": message["message"],
        "line": main["line_start"] if main and main["file_name"].endswith(own) else 0,
        "text": text_part.rstrip(), "help": help_part.rstrip(),
    }


def compiler_errors(output: str, exercise: str) -> list[dict[str, Any]]:
    errors = []
    for line in output.splitlines():
        if not line.startswith('{"reason":"compiler-message"'):
            continue
        message = json.loads(line)["message"]
        if message["level"] == "error" and message["spans"]:
            errors.append(explain_error(message, exercise))
    return errors


def functions(source: str) -> dict[str, str]:
    """Name -> text of every function that starts at any depth, up to the next one."""
    parts = re.split(r"^\s*(?:pub(?:\([^)]*\))? )?(?:const |async |unsafe |extern \"C\" )*fn (\w+)", source, flags=re.MULTILINE)
    return dict(zip(parts[1::2], parts[2::2]))


def test_results(output: str, tests: str, source: str) -> list[dict[str, Any]]:
    """Every test with its result, its message, and the functions of the exercise that it uses."""
    own = list(functions(source))
    passed = set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. ok$", output, re.MULTILINE))
    failed = set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. FAILED$", output, re.MULTILINE))
    blocks = dict(re.findall(r"^---- (\S+) stdout ----\n(.*?)(?=^---- |^failures:|\Z)", output, re.MULTILINE | re.DOTALL))
    results = []
    # A test ends at the first line that is only `}`.
    for name, body in re.findall(r"^#\[test\]\n(?:#\[[^\n]*\n)*fn (\w+)\(\)(.*?)^}", tests, re.MULTILINE | re.DOTALL):
        block = blocks.get(name, "")
        block = re.sub(r"^(note: run with .*|thread '.*?' \(\d+\) panicked at .*|stack backtrace:.*)\n?", "", block, flags=re.MULTILINE).strip()
        state = "ok" if name in passed else "failed" if name in failed else "never ended"
        results.append({
            "name": name.replace("_", " "), "state": state, "message": block,
            "todo": "not yet implemented" in block,
            "uses": [f for f in own if re.search(rf"\b{f}\b", body)],
        })
    return results


def explain_tests(results: list[dict[str, Any]]) -> dict[str, Any] | None:
    """A hint for the first test that fails for a real reason. Unfinished functions come last."""
    bad = [r for r in results if r["state"] != "ok"]
    first = next((r for r in bad if r["state"] == "failed" and not r["todo"]), None)
    if first is None:
        first = next((r for r in bad if r["state"] == "never ended"), None)
    if first is None:
        if not bad:
            return None
        names = ", ".join(f"`{n}`" for n in dict.fromkeys(n for r in bad for n in r["uses"])) or "a function"
        return {"hint": f"No mistakes so far. Still to write: {names}.", "chapter": "", "uses": bad[0]["uses"]}
    if first["state"] == "never ended":
        return {
            "hint": f"The test \"{first['name']}\" never ends. Look for a loop that never stops, a lock that is taken twice, "
                    "or a channel whose sender is never dropped.", "chapter": "", "uses": first["uses"]}
    text = str(first["message"])
    found = find(PANICS, text)
    if found:
        return {"hint": found[0], "chapter": found[1], "uses": first["uses"]}
    values = re.search(r"^\s*left: (.*)\n\s*right: (.*)", text, re.MULTILINE)
    hint = f"It compiles, but the test \"{first['name']}\" gets another result than it wants."
    if values:
        hint += difference(values[1], values[2])
    return {"hint": hint, "chapter": "", "uses": first["uses"]}


def difference(left: str, right: str) -> str:
    """What two values have in common, when that says something about the mistake."""
    if left.lower() == right.lower():
        return " Only capital letters differ."
    if re.sub(r"\s", "", left) == re.sub(r"\s", "", right):
        return " Only spaces or line ends differ."
    if left.startswith("[") and sorted(re.findall(r"[^\[\], ]+", left)) == sorted(re.findall(r"[^\[\], ]+", right)):
        return " The items are right, but their order is not."
    numbers = [re.fullmatch(r"-?\d+", v) for v in (left, right)]
    if all(numbers) and abs(int(left) - int(right)) == 1:
        return " You are off by one: check where your range starts and ends (`..` leaves out the end, `..=` includes it)."
    if {left, right} == {"true", "false"}:
        return " It is exactly the other way round."
    return " Compare the two values above and work out by hand what your code does with this input."
