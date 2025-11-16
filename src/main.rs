use heed::{
    Database, Env, RoIter, RoTxn, WithTls,
    types::{SerdeBincode, Str},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Task {
    a: String,
}

struct MyIter {
    txn: RoTxn<'static, WithTls>,
    iter: RoIter<'static, Str, SerdeBincode<Task>>,
}

fn create_iter(db: &Database<Str, SerdeBincode<Task>>, env: Env) -> heed::Result<MyIter> {
    let txn = env.static_read_txn()?;
    let iter = db.iter(&txn)?;
    Ok(MyIter { iter, txn })
}

fn main() {
    println!("Hello, world!");
}
