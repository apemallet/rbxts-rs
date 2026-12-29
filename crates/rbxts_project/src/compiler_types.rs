//! `@rbxts/compiler-types` for TypeScript 7.
//!
//! TypeScript 7 only accepts iterables with three type parameters. With the one-parameter `Iterable<T>` of the published
//! package, no loop or spread over anything but an array type-checks. rbxts-rs adds the other two when it reads the
//! file, so projects need no patched package.

const FILE: &str = "/@rbxts/compiler-types/types/Iterable.d.ts";

/// `text`, the content of the file at `path`, with three-parameter iterables when it is the package's file of them. A
/// package that has them already stays as it is.
pub(crate) fn for_typescript_7(path: &str, mut text: String) -> String {
    if !path.ends_with(FILE) || !text.contains("interface Iterable<T> {") {
        return text;
    }
    for name in ["Iterable", "IterableIterator", "AsyncIterable", "AsyncIterableIterator"] {
        text =
            text.replace(&format!("interface {name}<T>"), &format!("interface {name}<T, TReturn = any, TNext = any>"));
    }
    // what they extend and return: `Iterator<T>`, `AsyncIterator<T>` and the two iterable iterators
    text.replace("Iterator<T>", "Iterator<T, TReturn, TNext>")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUBLISHED: &str = "interface Iterable<T> {\n\t[Symbol.iterator](): Iterator<T>;\n}\n
interface AsyncIterableIterator<T> extends AsyncIterator<T> {\n\t[Symbol.asyncIterator](): AsyncIterableIterator<T>;\n}\n
interface IterableFunction<T> extends Iterable<T> {\n\t(): T;\n}\n";
    const PATCHED: &str = "interface Iterable<T, TReturn = any, TNext = any> {\n\t[Symbol.iterator](): Iterator<T, TReturn, TNext>;\n}\n
interface AsyncIterableIterator<T, TReturn = any, TNext = any> extends AsyncIterator<T, TReturn, TNext> {\n\t[Symbol.asyncIterator](): AsyncIterableIterator<T, TReturn, TNext>;\n}\n
interface IterableFunction<T> extends Iterable<T> {\n\t(): T;\n}\n";

    #[test]
    fn adds_the_parameters_once() {
        let path = "/game/node_modules/@rbxts/compiler-types/types/Iterable.d.ts";
        assert_eq!(for_typescript_7(path, PUBLISHED.to_owned()), PATCHED);
        assert_eq!(for_typescript_7(path, PATCHED.to_owned()), PATCHED);
    }

    #[test]
    fn leaves_other_files_alone() {
        assert_eq!(for_typescript_7("/game/src/Iterable.d.ts", PUBLISHED.to_owned()), PUBLISHED);
    }
}
