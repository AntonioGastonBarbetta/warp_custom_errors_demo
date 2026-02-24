# 🚀 Warp Custom Errors Demo — Structured HTTP Error Handling in Rust

![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange?logo=rust)
![Warp](https://img.shields.io/badge/Warp-Web%20Framework-blue)
![Tokio](https://img.shields.io/badge/Tokio-Async%20Runtime-blue)

---

## 📌 Overview

This project demonstrates professional custom HTTP error handling in Rust using
Warp, Tokio, and Serde.
It exposes endpoints that perform input validation and business logic while
returning structured JSON error responses with appropriate HTTP status codes.

The example focuses on controlled error mapping, consistent JSON error formats,
and preventing internal implementation details from being exposed.

---

## 🎯 Motivation

I publish small, focused Rust projects to demonstrate backend architecture
patterns and production-style error handling.
This example highlights how to define domain-specific errors and translate them
into clean HTTP responses in a web API built with Warp.

---

## 🧠 Concepts Demonstrated

- Custom application error types
- Structured JSON error responses
- HTTP status code mapping
- Input validation for path and query parameters
- Safe error exposure (no internal details leaked)
- Async request handling with Tokio

---

## ▶️ Running the Project

cargo run

The server starts at:

http://localhost:3030

---

## 🌐 Available Endpoints

GET /divide?a=<int>&b=<int>  
Divides two integers and returns the result.

Example success request:  
curl "http://localhost:3030/divide?a=10&b=2"

Example success response:  
{ "result": 5.0 }

---

If query parameters are invalid:  
curl "http://localhost:3030/divide?a=foo&b=2"

Response:  
{ "error": "invalid query parameters" }

---

If division by zero occurs:  
curl "http://localhost:3030/divide?a=10&b=0"

Response:  
{ "error": "division by zero" }

---

GET /users/{id}  
Returns a user by ID.

Example success request:  
curl "http://localhost:3030/users/1"

Example success response:  
{ "id": 1, "name": "Alice" }

---

If the user does not exist:  
curl "http://localhost:3030/users/999"

Response:  
{ "error": "user not found" }

---

All errors are returned in a consistent JSON format:

{ "error": "error message" }

---

## 🙋‍♂️ About Me

I'm a full stack developer from Argentina, with solid experience in Rust,
asynchronous programming, and backend-oriented systems.
I publish small, focused Rust projects like this one to demonstrate concrete
backend patterns, runtime behavior, and clean Rust design.

---

## 🤝 Let’s Connect

GitHub: https://github.com/AntonioGastonBarbetta/  
LinkedIn: https://www.linkedin.com/in/agbarbetta/  
Email: a.g.barbetta@gmail.com

---

## 📎 Code Summary

This program starts an asynchronous HTTP server using Warp on top of the
Tokio runtime.
It defines domain-specific application errors and maps them into structured
JSON HTTP responses with appropriate status codes.
Query and path parameters are validated before executing business logic, and
all error responses follow a consistent format without exposing internal
implementation details.
The example demonstrates production-style error handling in a Rust web API.