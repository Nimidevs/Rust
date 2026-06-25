// pub struct Account {
//     pub name: String,
//     pub balance: u64
// }

// impl Account {
//     fn new (name : String, amount: u64) -> Self {
//         Self {
//             name,
//             balance: amount
//         }
//     }

//     fn deposit(&mut self, amount: u64) -> u64 {
//         self.balance += amount;
//         self.balance
//     }

//     fn transfer(&mut self, account: &mut Account, amount: u64) -> u64 {
//         if(amount > self.balance){

//         }
//         self.balance -= amount;
//         account.balance += amount;
//         self.balance
//     }

//     fn withdraw(&mut self, amount: u64) -> u64 {
//         self.balance -= amount;
//         self.balance
//     }

//     fn balance(&self) -> u64 {
//         self.balance
//     }
// }