Each parser failure now has a named enum variant. Empty fields and invalid IDs become typed results that callers can match on instead of parsing strings or comparing error messages.
