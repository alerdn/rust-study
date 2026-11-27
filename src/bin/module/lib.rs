mod product;

pub use product::{Product, category::Category};

pub mod customer {
    pub struct Customer {
        id: u64,
        name: String,
        email: String,
    }

    impl Customer {
        pub fn new(name: String, email: String) -> Self {
            Customer { id: 1, name, email }
        }
    }
}

pub mod order {
    use crate::lib::{customer::Customer, product::Product};

    pub struct Order {
        id: u64,
        product: Product,
        customer: Customer,
        quantity: u32,
    }

    impl Order {
        pub fn new(product: Product, customer: Customer, quantity: u32) -> Self {
            Order {
                id: 1,
                product,
                customer,
                quantity,
            }
        }

        pub fn total(&self) {
            println!(
                "total: {}",
                self.quantity as f32 * self.product.get_amount()
            )
        }
    }
}
