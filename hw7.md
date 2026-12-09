#### CS 3270 – Programming Languages

# Project 7

## Name(s)

Yufei (Caitlin) Kuang

## Instructions on how to install compiler or interpreter

https://rust-lang.org/tools/install/

https://doc.rust-lang.org/book/ch01-01-installation.html

## Instructions on how to run and test program

In terminal, navigate to the "sudoku_solver" directory. Typing "cargo check" ensures the program
compiles. Typing "cargo test" runs the test file. To run the program, type "cargo run" and wait
for instructions to appear. Follow instructions to enter the name of the .txt file that holds the
Sudoku puzzle ("txt/" is not needed), then press enter. Pressing enter without entering a .txt file
name will automatically select sudoku-test1.txt. The program will then display the Sudoku puzzle
and its completed solution (or "This puzzle has no solution" if no solution is found).

## Questions

### 1. Provide a description of two constructs/features of the language that you found interesting (or was new to you) that you liked. Do not just list the constructs/features, but provide a description and why you liked them.

I found Rust's method of initializing variables interesting. It uses "=" as the assignment
operator, which is what I've come to expect from other languages I've used in the past, but it also
requires "let," which feels almost similar to let/let*/letrec in Racket that we've learned. I liked
how this allowed me to easily identify where variables were being declared and initialized in my
code, as including "let" distinguishes initialization from other assignments. Additionally, Rust's
method of initializing variables did not require me to declare what types they were, which I found
very convenient.

Rust's use of "mut" was also an interesting feature to me. In other languages, I'd expect most
variables to be mutable by default, and only when I don't want them to be mutable do I need to add
explicit keywords like "final." I'm curious as to what prompted the designer of Rust to implement
this, as I feel like most variables we work with are meant to be mutable and making the "mut"
keyword necessary was creating extra work. However, I did like this feature, as it prompted me to
think about whether a variable or parameter needed to be mutable every time I wrote one, and I
thought it provided a good "descriptor" to each variable (i.e. it signaled clearly which variables
were mutable).

### 2. Provide a description of two constructs/features of the language that you disliked or was hard to understand. Do not just list the constructs/features, but provide a description and why you disliked them.

I did not enjoy the need for references and dereferencing when implementing functions. Initially,
I didn't realize I  needed to think about which parameters should be references and which should
not, which resulted in a lot of errors in my initial design of the program. I then followed the
Rust debugger's suggestions and added references where needed, but that created additional
problems, such as parameters changing in the next loop of the recursion. In the end, I had to spend
additional time considering whether I needed "mut" or a reference when passing parameters into a
function.

Another feature I did not like about Rust was the need for types to be strictly the same.
Initially, I didn't realize a 2D array's dimensions in Rust used usize instead of u32, so when
writing functions with parameters row and col, I had their types set as u32, which produced errors
when running the code. Furthermore, Rust differentiated between &str and String, which created more
errors that I had to work through when debugging. At least in my view, these types are similar
enough in type and content to be interchangeable, and it seems to already be the case in other
languages like Java, Python, or even C++, so I didn't completely understand the need for this
differentiation. I disliked this feature because it seemed more inconvenient than helpful and
created a lot of extra debugging work.