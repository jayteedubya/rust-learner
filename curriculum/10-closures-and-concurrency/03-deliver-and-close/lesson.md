# Deliver messages and shut down a worker

The worker owns the sending end. In the loop, send each doubled input with `sender.send(value * 2)`. If the receiver has gone away, end the loop. When the worker returns, the only sender drops, which lets `receiver.iter()` finish. Join the worker after collecting messages.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Received: [2, 4, 6]` followed by `Worker stopped`.
