use crate::lib::product::category::Category;

pub struct Product {
    id: u64,
    description: String,
    amount: f32,
    category: Category,
}

impl Product {
    pub fn new(description: String, amount: f32, category: Category) -> Self {
        Product {
            id: 1,
            description,
            amount,
            category,
        }
    }

    pub fn get_amount(&self) -> f32 {
        self.amount
    }
}

pub mod category {
    pub enum Category {
        Eletronics,
        Clothing,
    }
}
