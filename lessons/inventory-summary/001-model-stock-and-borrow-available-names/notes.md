filter_map fits this helper because filtering and mapping happen together. It keeps the output borrowed from the input slice instead of allocating new strings.
