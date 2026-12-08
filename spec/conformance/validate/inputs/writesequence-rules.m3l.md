# Namespace: conformance.writesequence

## Change
- id: identifier @pk
- sequence: writesequence @index

## Mixed
- id: identifier @pk
- version: rowversion
- sequence: writesequence

## Loose
- id: identifier @pk
- sequence: writesequence?
