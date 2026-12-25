# Namespace: demo

## Order
* id: identifier @pk
+ customer_id: identifier @reference(Customer)
- total: decimal(12,2)
* address: object
  + city: string
  * zip: string

* * *

## Customer
* id: identifier @pk

### Relations
* <orders
  * target: Order.customer_id

___

## Color ::enum
* red "Red"
+ blue "Blue"
