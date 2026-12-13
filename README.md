# Rockhopper - cycle-accurate general-purpose uArch performance model

## Motivation 

[`penguin-perfmodel`](https://github.com/ucb-ee194-tapeout/penguin-perfmodel) is my attempt at an NPU/accelerator uArch performance model. It attempts to allow for generalized microarchitecture as it easily allows for new functional units, delays, and hardware resources. However, my belief is that it is not well designed to support other kinds of processors. 

Atlas is essentially a two-stage core with fetch and issue/execute. However, a typical out-of-order CPU core tends to have 1. many more stages, and 2. buffering between stages (FTQ, uOp buffers, issue queue, etc.). `penguin-perfmodel` kind of lacks the ability to represent multi-stage instructions like this, given that it essentially one-shots the schedule of an instruction via its issue cycle. This model aims to support deeper pipelines natively - the same basic principle of resource claims is used, but is a little more generic in implementation. Things like buffering fall out of this design naturally. 

Currently, this model supports a very rudimentary hypothetical out-of-order core. This structure should be able to extend to structures with learned timing (i.e. caches, predictors, prefetchers) as to represent a more realistic processor. 