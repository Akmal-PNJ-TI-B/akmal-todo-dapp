# Todo List DApp (Stellar Soroban)

## Description

This project is a simple Todo List decentralized application built using Soroban smart contracts on the Stellar blockchain.

This project is a modified version of the workshop example with additional features such as marking todos as completed.

## Features

* Create a new todo
* View all todos
* Delete a todo
* Mark a todo as completed

## Smart Contract Info

* Network: Testnet
* Contract ID: CBAZXRMQFXRJ5LDV35L7XZCJAUHIVOUPBMW7KH6TKTOWSVGG52BKBWJH

## How to Use

You can interact with the smart contract using Stellar CLI:

```bash
stellar contract invoke --id CBAZXRMQFXRJ5LDV35L7XZCJAUHIVOUPBMW7KH6TKTOWSVGG52BKBWJH --source-account akmalmushab --network testnet -- get_todos
```

## Tech Stack

* Rust (Soroban SDK)
* Stellar CLI
* Soroban Smart Contract

## Screenshot

![App Screenshot](screenshot.png)

## Notes

This project was created as part of the Build on Stellar Workshop.
