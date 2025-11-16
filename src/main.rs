use heed::{
    Database, Env, EnvOpenOptions, RoIter, RoTxn, WithTls,
    types::{SerdeBincode, Str},
};
use ouroboros::self_referencing;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Task {
    a: String,
}

impl Default for Task {
    fn default() -> Self {
        Self {
            a: "sample-task".into(),
        }
    }
}

#[self_referencing]
struct MyIter {
    txn: RoTxn<'static, WithTls>,
    #[borrows(txn)]
    #[not_covariant]
    iter: RoIter<'this, Str, SerdeBincode<Task>>,
}

impl<'a> std::iter::Iterator for MyIter {
    type Item = (String, Task);

    fn next(&mut self) -> Option<Self::Item> {
        self.with_iter_mut(|iter| match iter.next() {
            Some(Ok((k, v))) => Some((k.into(), v)),
            _ => None,
        })
    }
}

fn create_iter(db: &Database<Str, SerdeBincode<Task>>, env: Env) -> heed::Result<MyIter> {
    let txn = env.static_read_txn()?;
    MyIter::try_new(txn, |txn| db.iter(&txn))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env_path = "/tmp";

    let env = unsafe {
        EnvOpenOptions::new()
            .map_size(10 * 1024 * 1024) // 10MB
            .max_dbs(3)
            .open(env_path)?
    };
    let mut wtxn = env.write_txn()?;
    let db: Database<Str, SerdeBincode<Task>> = env.create_database(&mut wtxn, Some("tasks"))?;
    db.put(&mut wtxn, "sample-text", &Task::default())?;
    wtxn.commit()?;

    for task in create_iter(&db, env.clone())? {
        println!("{task:?}");
    }
    Ok(())
}
