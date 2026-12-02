# Author Notes

**December 24, 2026 · Return refused owned work**

The port already promises to return the original request. This exercise focuses on fulfilling that contract at the refusal branch rather than introducing a lossy intermediate API. The test drains the older work, retries the returned value directly at the port, then sends both results to the world. Only the latest revision can apply.
