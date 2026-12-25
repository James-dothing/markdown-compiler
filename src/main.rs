mod markdown_renderer;

fn char_to_hex(input:char) -> String {
    let mut buffer = [0u8; 4];
    let bytes = input.encode_utf8(&mut buffer).as_bytes();
    format!("[{}]", bytes.iter().map(|b| {format!("{:02X}", b)}).collect::<Vec<String>>().join(", "))
}

fn print_byte_ascii(input:&str) {
    for v in input.chars() {
        if v == '\r' {
            continue;
        } else if v == '\n' {
            print!("'\\n'\n")
        } else if v == '\t' {
            print!("'\\t', ")
        } else if v == ' ' {
            print!("'space', ");
        } else if v.is_ascii_alphanumeric() || "~`!@#$%^&*()_-+={}[]|\\:;\"'<>,.?/".contains(v) {
            print!("'{}', ", v);
        } else {
            print!("{}, ", char_to_hex(v));
        }
        
    }
}
fn main() {
    let input = std::fs::read_to_string("README.md").expect("brochaco");
    println!("{}", markdown_renderer::convert_inner_html(input.as_str()).expect("brochaco2"));
    //print_byte_ascii(input.as_str());
}
