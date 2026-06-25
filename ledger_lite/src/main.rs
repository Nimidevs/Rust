use std::collections::HashMap;
use std::io::{self, Write};

struct Account {
    name: String,
    balance: u64,
}

impl Account {
    fn new(name: &str, amount: u64) -> Self {
        Self {
            name: String::from(name),
            balance: amount,
        }
    }

    fn deposit(&mut self, amount: u64) -> u64 {
        self.balance += amount;
        self.balance
    }

    // fn transfer(&mut self, account: &mut Account, amount: u64) -> u64 {
    //     self.balance -= amount;
    //     account.balance += amount;
    //     self.balance
    // }

    fn withdraw(&mut self, amount: u64) -> u64 {
        self.balance -= amount;
        self.balance
    }

    // fn balance(&self) -> u64 {
    //     self.balance
    // }
}


struct Transactions {
    transaction_type: TransactionType,
    from: Option<String>,
    to: Option<String>,
    amount: u64,
}
impl Transactions {
    fn new(
        transaction_type: TransactionType,
        from: Option<String>,
        to: Option<String>,
        amount: u64,
    ) -> Self {
        Self {
            transaction_type,
            from,
            to,
            amount,
        }
    }
}


enum TransactionType {
    Deposit,
    Withdraw,
    Transfer,
}

fn main() {
    let mut accounts_map: HashMap<String, Account> = HashMap::new();
    let mut transactions: Vec<Transactions> = Vec::new();

    loop {
        print!("> "); /*Prompt user for input */
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        let command_vector: Vec<&str> = input.split_whitespace().collect();

        match command_vector.as_slice() {
            ["create", account_name] => {
                let account_name = *account_name;
                let new_account: Account = Account::new(account_name, 0);
                accounts_map.insert(account_name.to_string(), new_account);
                println!("Account {} created successfully ", account_name)
            }
            ["transfer", account_name1, account_name2, amount] => {
                let sender_name = *account_name1;
                let receiver_name = *account_name2;

                let amount = *amount;
                let amount = match amount.trim().parse() {
                    Ok(number) => number,
                    Err(_) => {
                        println!("Enter numbers only");
                        continue;
                    }
                };

                {
                    let Some(sender_account) = accounts_map.get_mut(sender_name) else {
                        return;
                    };
                    sender_account.withdraw(amount);
                }

                let Some(receiver_account) = accounts_map.get_mut(receiver_name) else {
                    return;
                };
                receiver_account.deposit(amount);

                let transaction = Transactions::new(
                    TransactionType::Transfer,
                    Some(sender_name.to_string()),
                    Some(receiver_name.to_string()),
                    amount,
                );
                transactions.push(transaction);
                println!(
                    "Transfer from {} to {} successfull",
                    sender_name, receiver_name
                )
            }
            ["withdraw", account_name, amount] => {
                let account_name = *account_name;
                let amount = *amount;
                let amount = match amount.trim().parse() {
                    Ok(number) => number,
                    Err(_) => {
                        println!("Enter numbers only");
                        continue;
                    }
                };
                let Some(account) = accounts_map.get_mut(account_name) else {
                    return;
                };
                account.withdraw(amount);
                let transaction = Transactions::new(
                    TransactionType::Withdraw,
                    Some(account_name.to_string()),
                    None,
                    amount,
                );
                transactions.push(transaction);
                println!("{} withdrawn successfully from {}", amount, account_name)
            }
            ["deposit", account_name, amount] => {
                let account_name = *account_name;
                let amount = *amount;
                let amount = match amount.trim().parse() {
                    Ok(number) => number,
                    Err(_) => {
                        println!("Enter numbers only");
                        continue;
                    }
                };
                let Some(account) = accounts_map.get_mut(account_name) else {
                    return;
                };
                account.deposit(amount);
                let transaction = Transactions::new(
                    TransactionType::Deposit,
                    None,
                    Some(account_name.to_string()),
                    amount,
                );
                transactions.push(transaction);
                println!("{} successfully deposited into {}", amount, account_name)
            }
            ["balance", account_name] => {
                let account_name = *account_name;
                let Some(account) = accounts_map.get_mut(account_name) else {
                    return;
                };
                println!("{} Account balance is {}", account_name, account.balance)
            }
            ["history"] => {
                for elem in transactions.iter() {
                    match elem.transaction_type {
                        TransactionType::Deposit => {
                            let Some(ref deposit_account_name) = elem.to else {
                                return;
                            };
                            println!("Deposit {} into {}", elem.amount, deposit_account_name)
                        }
                        TransactionType::Transfer => {
                            let Some(ref from_account_name) = elem.from else {
                                return;
                            };
                            let Some(ref to_account_name) = elem.to else {
                                return;
                            };
                            println!(
                                "Tranfer {} from {} to {}",
                                elem.amount, from_account_name, to_account_name
                            )
                        }
                        TransactionType::Withdraw => {
                            let Some(ref from_account_name) = elem.from else {
                                return;
                            };
                            println!("Withdraw {} from {}", elem.amount, from_account_name)
                        }
                    }
                }
                // println!("{:#?}", transactions);
            }
            ["exit"] => break,
            _ => println!("unknown command"),
        }
    }
}
