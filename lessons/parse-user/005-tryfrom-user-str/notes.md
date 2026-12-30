TryFrom communicates that parsing can fail and gives callers a standard conversion shape. Delegating keeps one parsing implementation instead of two drifting copies.
