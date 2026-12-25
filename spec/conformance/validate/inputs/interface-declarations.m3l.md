# Namespace: conformance.interface

## Timed ::interface
- starts: integer
- ends: integer @index
- @unique(starts, ends)
- @check("ends >= starts")

### Indexes
- by_end
  - fields: [ends]

### PrimaryKey
- fields: [starts, ends]

### Metadata
- domain: "calendar"

## Shift : Timed
- id: identifier @pk
- @unique(starts, ends)
- @check("ends >= starts")

## Night : Shift
- depth: integer
