use clap::Parser;
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// 生成uuid
    #[arg(short, long)]
    uuid: Option<u32>,

    /// 英文逗号分割
    #[arg(short, long)]
    distinct: Option<String>,
}

fn main() {
    let args = Args::parse();

    if let Some(num) = args.uuid {
        for _ in 0..num {
            println!("{}", Uuid::new_v4().to_string().replace("-", ""))
        }
    }

    if let Some(string) = args.distinct {
        let array: HashSet<&str> = string.split(",").collect();
        array.into_iter().for_each(|str| {
            println!("{}",str)
        })
    }
}
