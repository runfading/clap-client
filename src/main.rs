use std::io::Read;

use clap::Parser;

/// html地址只支持网络链接
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// html地址只支持网络链接
    #[arg(short, long)]
    url: String,
}

fn main() {
    let args = Args::parse();

    let res = if args.url.starts_with("http") || args.url.starts_with("https") {
        println!("网络文件");
        html2text::from_read(
            reqwest::blocking::get(&args.url)
                .unwrap()
                .text()
                .unwrap()
                .as_bytes(),
            80,
        )
        .unwrap()
    } else {
        println!("本地文件");

        let mut res_string = String::new();
        std::fs::File::open(&args.url)
            .unwrap()
            .read_to_string(&mut res_string)
            .unwrap();

        html2text::from_read(res_string.as_bytes(), 80).unwrap()
    };

    std::fs::write("output.txt", res).unwrap();
}
