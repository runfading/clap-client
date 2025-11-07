use clap::{Parser, ValueEnum};

mod api;
mod data;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// 城市名称
    #[arg(short, long)]
    city: String,

    /// 业务类型
    #[arg(short, long)]
    business: BusinessType,
}

#[derive(Debug, Copy, Clone, ValueEnum)]
enum BusinessType {
    EL,
    OL,
    OTHER,
}

fn main() {
    let args = Args::parse();

    println!("{:?}", args);
}
