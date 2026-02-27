use std::ops::Add;
use spacetimedb::{duration, reducer, table, Identity, ReducerContext, ScheduleAt, Table, TimeDuration, Timestamp};

/// Tables

#[table(accessor = account, public)]
pub struct Account {
    #[primary_key]
    pub user_id: Identity,
    #[auto_inc]
    pub acc_id: u32,
}

#[table(accessor = bank, public)]
pub struct Bank{
    #[primary_key]
    pub acc_id: u32,
    pub amount: u64,
}

#[table(accessor = benchmark_schedule, public, scheduled(benchmark_stop_scheduled_reducer))]
pub struct BenchmarkSchedule{
    #[primary_key]
    #[auto_inc]
    pub scheduled_id: u64,
    pub scheduled_at: ScheduleAt,
    pub start_time: Timestamp
}

/// Server side Reducer

#[reducer(init)]
pub fn server_init(ctx:&ReducerContext){
    let server = ctx.db.account().insert(Account{user_id: ctx.identity(), acc_id: 0});
    ctx.db.bank().insert(Bank{acc_id:server.acc_id, amount:0});

}

#[reducer(client_connected)]
pub fn identity_connected(ctx: &ReducerContext)  {
    if let Some(_account) = ctx.db.account().user_id().find(ctx.sender()) {

    }else {
        let acc = ctx.db.account().insert(Account{user_id: ctx.sender(), acc_id: 0});
        ctx.db.bank().insert(Bank{acc_id: acc.acc_id, amount:0});
    }
}

#[reducer(client_disconnected)]
pub fn identity_disconnected(ctx: &ReducerContext) {
    if let Some(account) = ctx.db.account().user_id().find(ctx.sender()) {
        ctx.db.bank().acc_id().delete(account.acc_id);
        ctx.db.account().user_id().delete(ctx.sender());
    }
    // Called everytime a client disconnects
}

#[reducer]
pub fn benchmark_stop_scheduled_reducer(_ctx: &ReducerContext, _schedule: BenchmarkSchedule) -> Result<(), String> {

    Ok(())
}

/// client Reducer

#[reducer]
pub fn start_benchmark(ctx: &ReducerContext, duration: TimeDuration) -> Result<(), String> {
    let bank_accounts = ctx.db.bank().iter().collect::<Vec<Bank>>();
    let server_acc = ctx.db.account().user_id().find(ctx.identity()).unwrap();
    for account in bank_accounts {
        if account.acc_id == server_acc.acc_id {
            ctx.db.bank().acc_id().update(Bank{acc_id: account.acc_id, amount:0});
        }else{
            ctx.db.bank().acc_id().update(Bank{acc_id: account.acc_id, amount:1000000});
        }

    }
    ctx.db.benchmark_schedule().insert(BenchmarkSchedule{scheduled_id: 0, scheduled_at: ctx.timestamp.add(duration).into(), start_time: ctx.timestamp});
    Ok(())
}

#[reducer]
pub fn transfer_money(ctx: &ReducerContext, target_id: u32, amount: u64) -> Result<(), String> {
    let server_acc = ctx.db.account().user_id().find(ctx.identity()).unwrap();
    let server_bank = ctx.db.bank().acc_id().find(server_acc.acc_id).unwrap();
    let self_account = ctx.db.account().user_id().find(ctx.sender()).unwrap();
    let self_bank = ctx.db.bank().acc_id().find(self_account.acc_id).unwrap();
    if self_bank.amount < amount {
        return Err(format!("user {} doesn't have enough funds to transfer {}", self_account.acc_id, amount));
    }
    if let Some(target_bank) = ctx.db.bank().acc_id().find(target_id){
        ctx.db.bank().acc_id().update(Bank{acc_id: server_bank.acc_id, amount:server_bank.amount + amount});
        ctx.db.bank().acc_id().update(Bank{acc_id: target_bank.acc_id, amount:target_bank.amount + amount});
        ctx.db.bank().acc_id().update(Bank{acc_id: self_bank.acc_id, amount:self_bank.amount - amount});
    } else {
        return Err(format!("user {}, tried to transfer money to {} but target doesn't exist", self_account.acc_id, target_id))
    }
    Ok(())
}
