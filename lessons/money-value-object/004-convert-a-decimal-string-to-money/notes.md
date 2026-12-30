Parsing money through TryFrom gives callers a standard fallible conversion API. Using integer minor units and checked arithmetic avoids floating-point rounding, overflow surprises, and panics.
