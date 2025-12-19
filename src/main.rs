use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let cleaned_args = &args[1..];

    if cleaned_args.is_empty() {
        println!();
        return;
    }

    match cleaned_args[0].as_str() {
        "-n" => {
            let stiched_string = cleaned_args[1..]
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>();
            print!("{}", stiched_string.join(" "));
        }
        _ => {
            let stiched_string = cleaned_args.iter().map(|s| s.as_str()).collect::<Vec<_>>();
            println!("{}", stiched_string.join(" "));
        }
    }
}
