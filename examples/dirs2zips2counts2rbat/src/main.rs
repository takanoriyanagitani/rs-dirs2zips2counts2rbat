use std::io;
use std::process::ExitCode;

use io::BufWriter;
use io::Write;

use arrow::record_batch::RecordBatch;

use arrow::json::LineDelimitedWriter;

use rs_dirs2zips2counts2rbat::stdin2dirnames2counts2batch;

fn print_rbat(r: &RecordBatch) -> Result<(), io::Error> {
    let o = io::stdout();
    let mut ol = o.lock();
    {
        let bw = BufWriter::new(&mut ol);
        let mut ldw = LineDelimitedWriter::new(bw);
        ldw.write(r).map_err(io::Error::other)?;
        ldw.finish().map_err(io::Error::other)?;
        let mut bw = ldw.into_inner();
        bw.flush()?;
    }
    ol.flush()
}

fn sub() -> Result<(), io::Error> {
    let cinfo: RecordBatch = stdin2dirnames2counts2batch()?;
    print_rbat(&cinfo)?;
    Ok(())
}

fn main() -> ExitCode {
    match sub() {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
