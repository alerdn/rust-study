mod lib;

use crate::lib::customer::Customer;
use crate::lib::order::Order;
use crate::lib::{Product, Category};


fn main() {
    let customer = Customer::new(
        "Alexandre Nascimento".to_string(),
        "alexandre@mail.com".to_string(),
    );

    let product = Product::new("Macbook".to_string(), 15000.40, Category::Eletronics);

    let order = Order::new(product, customer, 2);

    order.total();
}
