#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

const TODO_DATA: Symbol = symbol_short!("TODO_DATA");

#[contract]
pub struct TodoContract;

#[contractimpl]
impl TodoContract {
    pub fn get_todos(env: Env) -> Vec<Todo> {
        env.storage()
            .instance()
            .get(&TODO_DATA)
            .unwrap_or(Vec::new(&env))
    }

    pub fn create_todo(env: Env, title: String) -> String {
        let mut todos: Vec<Todo> = env
            .storage()
            .instance()
            .get(&TODO_DATA)
            .unwrap_or(Vec::new(&env));

        let id = todos.len() as u64 + 1;

        let todo = Todo {
            id,
            title,
            done: false,
        };

        todos.push_back(todo);
        env.storage().instance().set(&TODO_DATA, &todos);

        String::from_str(&env, "Todo created successfully")
    }

    pub fn complete_todo(env: Env, id: u64) -> String {
        let mut todos: Vec<Todo> = env
            .storage()
            .instance()
            .get(&TODO_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..todos.len() {
            let mut todo = todos.get(i).unwrap();

            if todo.id == id {
                todo.done = true;
                todos.set(i, todo);
                env.storage().instance().set(&TODO_DATA, &todos);

                return String::from_str(&env, "Todo marked as completed");
            }
        }

        String::from_str(&env, "Todo not found")
    }

    pub fn delete_todo(env: Env, id: u64) -> String {
        let mut todos: Vec<Todo> = env
            .storage()
            .instance()
            .get(&TODO_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..todos.len() {
            if todos.get(i).unwrap().id == id {
                todos.remove(i);
                env.storage().instance().set(&TODO_DATA, &todos);

                return String::from_str(&env, "Todo deleted successfully");
            }
        }

        String::from_str(&env, "Todo not found")
    }
}

mod test;