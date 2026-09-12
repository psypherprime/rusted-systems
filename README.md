This project aims to rewrite some of the unix tools in Rust to order to gain understanding
of both the tooling and the rust language.

Here I will also document what I learned in each iteration/segment of the project.

1. Started as various exit styles, I looked into `Exitcode`, and played with how different exit codes are handled.
2. With the aim to create this project as a library, I looked into how the rust crate(projects) are structured. Learned about lib.rs. bin/ etc, Source documentation [here](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html) and [StackOverflow](https://stackoverflow.com/questions/57756927/rust-modules-confusion-when-there-is-main-rs-and-lib-rs).
3. 