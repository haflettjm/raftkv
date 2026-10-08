# RaftKV

## Distributed Key/Value Store in Rust

### Brief

  This is a single KV store with an;
  append-only log storage engine, using TCP protocol, with a cli client
  Will be conccurrent with running benchmarks and performance monitoring.

### Summary of goals

  Able to spin a 3-node cluster
  that can survive a killed leader mid-write with no lost ack
