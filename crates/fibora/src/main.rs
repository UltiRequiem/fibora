use clap::Parser;
use fibora::fibonacci;

#[derive(Debug, Parser)]
#[clap(author = "Eliaz Bobadilla", version, about = "Fibonacci CLI Utilities.", long_about = None)]
struct Cli {
    number: usize,
}

fn main() {
    let cli = Cli::parse();

    println!("{:?}", fibonacci(cli.number));
}
