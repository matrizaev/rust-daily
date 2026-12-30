A shared handle lets each request read the same index. Writes will need to hold exclusive access across the entire check and insert.
