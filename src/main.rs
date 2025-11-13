use clap::{arg, Parser, ValueEnum};
use coordtransform::{gcj02_to_wgs84, wgs84_to_gcj02};
use std::fs::File;
use std::io::Read;
use std::ops::Add;
use std::str::FromStr;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// 线
    #[arg(short, long)]
    line: Option<String>,

    /// 点 112.00,30.00
    #[arg(short, long)]
    point: Option<Point>,

    /// line处理方案
    #[arg(short, long)]
    deal: Option<LineDealType>,

    #[arg(short, long)]
    ct: Option<CoordTransform>,
}

#[derive(Debug, Clone)]
struct Point {
    lat: f64,
    lng: f64,
}

impl FromStr for Point {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(',').collect();

        if parts.len() != 2 {
            return Err("expected exactly two comma-separated values".into());
        }

        let x = parts[0].parse::<f64>().map_err(|e| format!("{}{}",parts[0], e))?;
        let y = parts[1].parse::<f64>().map_err(|e| format!("{}{}",parts[1], e))?;

        Ok(Self { lng: x, lat: y })
    }
}

#[derive(Default, Debug, Copy, Clone, ValueEnum)]
enum LineDealType {
    #[default]
    /// line string转java code
    Ltj,
    /// line string转高德轨迹回放
    Show,
}

#[derive(Default, Debug, Copy, Clone, ValueEnum)]
enum CoordTransform {
    #[default]
    WG,
    GW,
}

fn main() {
    let args = Args::parse();

    if let Some(mut line_str) = args.line {
        {
            if !line_str.starts_with("LINESTRING") {
                if let Ok(mut file) = File::open(&line_str) {
                    line_str.clear();
                    file.read_to_string(&mut line_str).unwrap();
                } else {
                    println!("-l 参数不正确，必须LINESTRING开头或是文件地址");
                    return;
                }
            }

            let deal_type = args.deal.unwrap_or_default();
            match deal_type {
                LineDealType::Ltj => {
                    println!("{}", line_to_java_code(line_str));
                }
                LineDealType::Show => {
                    let vec = line_to_show(line_str, args.ct.unwrap_or_default());
                    println!("{:?}", vec);
                }
            }
        }
    }

    if let Some(point) = args.point {
        let transform = point_transform(point, args.ct.unwrap_or_default());
        println!("{:?}", transform)
    }
}

fn line_to_show(mut line_str: String, coord_transform: CoordTransform) -> Vec<[f64; 2]> {
    // 去前后括号
    line_str = line_str
        .replace("LINESTRING", "")
        .trim_start_matches(" (")
        .trim_start_matches("(")
        .trim_end_matches(")")
        .to_string();

    let vec = line_str.split(",").collect::<Vec<&str>>();

    println!("长度{}", &vec.len());
    let mut res = Vec::new();
    vec.into_iter().for_each(|item| {
        // 切割
        let x = item.trim().splitn(2, " ").collect::<Vec<&str>>();
        // 转Point
        let item = [x[0], x[1]];
        let point_str = String::from(item[0]).add(",").add(item[1]);
        // 坐标系转换，这里可以直接unwrap
        let point = point_transform(point_str.parse::<Point>().unwrap(), coord_transform);
        res.push([point.0, point.1]);
    });

    res
}

fn line_to_java_code(mut line_str: String) -> String {
    // 去前后括号
    line_str = line_str
        .replace("LINESTRING", "")
        .trim_start_matches(" (")
        .trim_end_matches(")")
        .to_string();

    let vec = line_str.split(",").collect::<Vec<&str>>();

    println!("长度{}", &vec.len());
    // 组装
    // let mut  res = vec![];
    /*let res:Vec<_> = */
    let mut index = 0;
    let start_str = "List<GpsPoint> gpsPoint = Lists.newArrayList(";
    let point_start_str = "GpsPoint gpsPoint";
    let point_end_str = "= new GpsPoint();";

    let point_field = "gpsPoint";
    let point_set_f = ".setPoint(new Point(";

    let list = vec
        .into_iter()
        .map(|item| {
            let x = item.trim().splitn(2, " ").collect::<Vec<&str>>();
            [x[0], x[1]]
        })
        .collect::<Vec<_>>();

    let array_len = list.len();
    let mut res = String::new();
    for item in list.into_iter() {
        res = res
            .add(point_start_str)
            .add(format!("{}", index).as_str())
            .add(point_end_str)
            .add(point_field)
            .add(format!("{}", index).as_str())
            .add(point_set_f)
            .add(format!("{},{}", item[1], item[0]).as_str())
            .add("));");
        index += 1;
    }
    println!("{}", res);

    let mut res = String::from(start_str);
    for i in 0..array_len {
        res += "gpsPoint";
        res += format!("{}", i).as_str();
        res += ","
    }

    format!("{}{}", res.trim_end_matches(","), ");")
}

fn point_transform(point: Point, coord_transform: CoordTransform) -> (f64, f64) {
    let point = (point.lng, point.lat);
    match coord_transform {
        CoordTransform::WG => wgs84_to_gcj02(point.0, point.1),
        CoordTransform::GW => gcj02_to_wgs84(point.0, point.1),
    }
}
