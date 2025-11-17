use clap::Parser;
use uuid::Uuid;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// 生成uuid
    #[arg(short, long)]
    uuid: Option<u32>,
}

fn main() {
    let args = Args::parse();

    if let Some(num) = args.uuid {
        for _ in 0..num {
            println!("{}", Uuid::new_v4().to_string().replace("-", ""))
        }
    }
}
