mod module_bindings;
use module_bindings::*;
use std::env;
use std::env::consts::OS;
use std::ops::{Sub, SubAssign};
use std::thread::sleep;
use std::time::{Duration, SystemTime};
use spacetimedb_sdk::{DbContext, Table, Timestamp};

fn main() {
    // The URI of the SpacetimeDB instance hosting our chat module.
    let host: String = env::var("SPACETIMEDB_HOST").unwrap_or("https://maincloud.spacetimedb.com".to_string());

    // The module name we chose when we published our module.
    let db_name: String = env::var("SPACETIMEDB_DB_NAME").unwrap_or("dovosbenchmark".to_string());

    // Connect to the database
    let conn = DbConnection::builder()
        .with_database_name(db_name)
        .with_uri(host)
        .with_confirmed_reads(false)
        .on_connect(|ctx, id, _| {
            // Subscribe to the person table
            ctx.subscription_builder()
                .on_applied(|_ctx| println!("Subscripted to the person table"))
                .on_error(|_ctx, e| eprintln!("There was an error when subscring to the person table: {e}"))
                .add_query(|q| q.from.bank())
                .add_query(|q| q.from.benchmark_schedule())
                .add_query(|q| q.from.account().r#where(|x| {x.user_id.eq(id)}))
                .subscribe();
            println!("Connected to SpacetimeDB");
        })
        .on_connect_error(|_ctx, e| {
            eprintln!("Connection error: {:?}", e);
            std::process::exit(1);
        })
        .build()
        .expect("Failed to connect");

    conn.run_threaded();

    // Register a callback for when rows are inserted into the person table
    conn.db().benchmark_schedule().on_insert(|_ctx, _schedule| {
        println!("benchmark start");
    });
    conn.db().benchmark_schedule().on_delete(|ctx, schedule| {
        println!("benchmark stop. it ran {:?} ys", Timestamp::from_system_time(SystemTime::now()).time_duration_since(schedule.start_time));

    });

    loop {
        if !conn.is_active(){
            sleep(Duration::from_millis(100));
        }
        else if conn.db.benchmark_schedule().count() != 0{
            benchmark(&conn);
            sleep(Duration::from_micros(10000))
        } else {
            sleep(Duration::from_millis(100))
            //println!("Press any key to exit...");
            //if let Result::Ok(_) = io::stdin().read(&mut [0u8]){
            //    break;
            //}
        }
    }

}

fn benchmark(conn: &DbConnection) {
    let self_id = conn.db.account().user_id().find(&conn.identity()).unwrap();
    let target = conn.db.bank().iter().filter(|bank| bank.acc_id != self_id.acc_id && bank.acc_id != 1).min_by_key(|bank| bank.amount).unwrap().acc_id;
    match conn.reducers.transfer_money(target, 1u64){
        Ok(_) => {}
        Err(e) => { println!("{}",e) }
    }
}
