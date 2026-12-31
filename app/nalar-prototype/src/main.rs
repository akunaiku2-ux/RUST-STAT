fn main() {
    if let Err(error) = nalar_prototype::native::run() {
        eprintln!("nalar-prototype: {error}");
        std::process::exit(1);
    }
}
