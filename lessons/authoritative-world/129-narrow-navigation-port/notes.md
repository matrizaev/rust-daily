# Author Notes

**December 20, 2026 · Application-owned capability ports**

Reuses lesson 74’s application-owned port concept, but this worker capability accepts a value and transfers no world authority. The recording implementation checks that invalid requests never cross the port.

`dispatch_route` does not guarantee queuing: one worker can finish inline and another can retain the input. `WorkerRejected` returns the original request without claiming why the worker refused it.
