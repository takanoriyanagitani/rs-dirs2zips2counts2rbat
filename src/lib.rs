pub use arrow;

use std::io;
use std::sync::Arc;

use io::BufRead;

use arrow::record_batch::RecordBatch;

use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;

use arrow::array::UInt64Array;
use arrow::array::UInt64Builder;

use arrow::array::StringArray;
use arrow::array::StringBuilder;

use rs_dir2zips2count::dir2zipnames2total_count_default;

pub fn reader2dirnames<R>(rdr: R) -> impl Iterator<Item = Result<String, io::Error>>
where
    R: BufRead,
{
    rdr.lines()
}

pub fn stdin2dirnames() -> impl Iterator<Item = Result<String, io::Error>> {
    reader2dirnames(io::stdin().lock())
}

pub fn dirnames2counts<I>(dirnames: I) -> impl Iterator<Item = Result<(String, usize), io::Error>>
where
    I: Iterator<Item = Result<String, io::Error>>,
{
    dirnames.map(|rdirname| {
        rdirname.and_then(|dirname: String| {
            dir2zipnames2total_count_default(&dirname).map(|cnt: usize| (dirname, cnt))
        })
    })
}

pub fn pairs2batch<I>(
    pairs: I,
    colname_dir: &str,
    colname_count: &str,
) -> Result<RecordBatch, io::Error>
where
    I: Iterator<Item = Result<(String, usize), io::Error>>,
{
    let mut dir_builder = StringBuilder::new();
    let mut count_builder = UInt64Builder::new();

    for pair in pairs {
        match pair {
            Ok((dir, cnt)) => {
                dir_builder.append_value(dir);
                count_builder.append_value(cnt as u64);
            }
            Err(e) => return Err(e),
        }
    }

    let dir_array: StringArray = dir_builder.finish();
    let count_array: UInt64Array = count_builder.finish();

    let schema = Arc::new(Schema::new(vec![
        Field::new(colname_dir, DataType::Utf8, false),
        Field::new(colname_count, DataType::UInt64, false),
    ]));

    RecordBatch::try_new(schema, vec![Arc::new(dir_array), Arc::new(count_array)])
        .map_err(io::Error::other)
}

pub fn reader2dirnames2counts2batch<R>(rdr: R) -> Result<RecordBatch, io::Error>
where
    R: BufRead,
{
    let dirnames = reader2dirnames(rdr);
    let pairs = dirnames2counts(dirnames);
    pairs2batch(pairs, "dirname", "count")
}

pub fn stdin2dirnames2counts2batch() -> Result<RecordBatch, io::Error> {
    reader2dirnames2counts2batch(io::stdin().lock())
}
