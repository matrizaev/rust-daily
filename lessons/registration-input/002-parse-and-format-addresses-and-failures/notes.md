FromStr gives callers the familiar "text".parse::<EmailAddress>() API. Delegating to TryFrom avoids two validation implementations that can drift apart.
