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

    let res = html2text::from_read(
        reqwest::blocking::get(&args.url)
            .unwrap()
            .text()
            .unwrap()
            .as_bytes(),
        80,
    )
    .unwrap();
    std::fs::write("output.txt", res).unwrap();
}
