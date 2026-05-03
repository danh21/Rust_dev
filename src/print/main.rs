use std::fmt; // Import `fmt`

// This structure cannot be printed either with `fmt::Display` or with `fmt::Debug`.
#[allow(dead_code)] // disable `dead_code` which warn against unused module
struct UnPrintable(i32);

// The `derive` attribute automatically creates the implementation required to make this `struct` printable with `fmt::Debug`.
#[derive(Debug)]
#[allow(dead_code)]
struct Structure(i32);

// Put a `Structure` inside of the structure `Deep`. Make it printable also.
#[derive(Debug)]
#[allow(dead_code)]
struct Deep(Structure);

#[derive(Debug)]
#[allow(dead_code)]
struct Person<'a> {
    name: &'a str,
    age: u8
}


// A structure holding two numbers. `Debug` will be derived so the results can be contrasted with `Display`.
#[derive(Debug)]
struct Complex{
    real: f64,
    imag: f64,
}

// Implement `Display` for `Complex`.
impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.imag >= 0.0 {
            write!(f, "{} + {}i", self.real, self.imag)
        } else {
            write!(f, "{} - {}i", self.real, self.imag.abs())
        }
    }
}


// Define a structure named `List` containing a `Vec`.
struct List(Vec<i32>);

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Extract the value using tuple indexing, and create a reference to `vec`.
        let vec = &self.0;

        write!(f, "[")?;

        // Iterate over `v` in `vec` while enumerating the iteration index in `index`.
        for (index, v) in vec.iter().enumerate() {
            // Use the ? operator to return on errors.
            if index != 0 { write!(f, ", ")?; }
            write!(f, "{}: {}", index, v)?;
        }

        // Close the opened bracket and return a fmt::Result value.
        write!(f, "]")
    }
}



fn main() {
// Block comments can also be used within expressions:
    let x = 5 + /* 90 + */ 5;
    println!("Is `x` 10 or 100? x = {}", x);

// In general, the `{}` will be automatically replaced with any arguments. These will be stringified.
    println!("{} days", 31);

// Positional arguments can be used. Specifying an integer inside `{}` determines which additional argument will be replaced. 
    // Arguments start at 0 immediately after the format string.
    println!("{0}, this is {1}. {1}, this is {0}", "Alice", "Bob");

// As can named arguments.
    println!("{subject} {verb} {object}",
             object="the lazy dog",
             subject="the quick brown fox",
             verb="jumps over");

// Different formatting can be invoked by specifying the format character after a `:`.
    println!("Base 10:               {}",   69420); // 69420
    println!("Base 2 (binary):       {:b}", 69420); // 10000111100101100
    println!("Base 8 (octal):        {:o}", 69420); // 207454
    println!("Base 16 (hexadecimal): {:x}", 69420); // 10f2c


// You can right-justify text with a specified width. This will output "    1". (Four white spaces and a "1", for a total width of 5.)
    println!("{number:>5}", number=1);

// You can pad numbers with extra zeroes,
    println!("{number:0>5}", number=1); // 00001
// and left-adjust by flipping the sign. This will output "10000".
    println!("{number:0<5}", number=1); // 10000

// You can use named arguments in the format specifier by appending a `$`.
    println!("{number:0>width$}", number=1, width=5);

// For Rust 1.58 and above, you can directly capture the argument from a surrounding variable. 
    let number: f64 = 1.0;
    let width: usize = 5;
    println!("{number:>width$}");

    
// `Structure` is printable!
    println!("Now {:?} will print!", Deep(Structure(7)));

    let name = "Peter";
    let age = 27;
    let peter = Person { name, age };
    // Pretty print
    println!("{:#?}", peter);


// let complex_num = Complex { real: 3.3, imag: -7.2 };
    println!("Display: {}", complex_num);
    println!("Debug: {:?}", complex_num);


// implementing fmt::Display for a Vec
    let v = List(vec![1, 2, 3]);
    println!("{}", v);

}   