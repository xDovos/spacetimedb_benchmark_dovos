# SpacetimeDB Rust Client

A basic benchmark for Spacetimedb. it tests:
- calling reducer asap (1microsecond sleep, configurable in the client)
- getting subscriptions on the data.
- the clients send as long as a scheduled reducer is scheduled
  - spacetime call dovosbenchmark -s maincloud start_benchmark [1000000] to schedule the reducer time in microseconds
  - clients will call longer than the given time because the subscription callback takes too long to get back (especially if all clients are on the same machine)


## Setup

- start the localhost server or change the url to maincloud and change the module name so that you have access to the metrics dashboard
- run spacetime publish
- run spawn_clients.cmd (you can configure it by editing it. currently spawns 10 clients per execution.
- run spacetime call dovosbenchmark -s local start_benchmark [1000000]
- run spacetime sql dovosbenchmark "SELECT * FROM bank" to see the results. 
  - acc_id 1 is the amount of transactions done.