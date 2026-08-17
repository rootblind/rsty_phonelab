# RSTY PHONELAB

This project is a homelab using old Android phones set up as distributed linux systems that execute tasks requested by the client. 
Which in this case, is the web application that acts as an interface for the worker phones.

The technologies were selected in order to form a rust fullstack, as it is a memory-safe, fast and modern programming language, and because I built this project with the intent to familiarize myself with it as a backend and web technology.

## Backend

- The API servers are built using rocket
- Requests are done through `reqwest`
- No database required

## Frontend

- Yew framework for building the UI components and compile the web assembly
- Tailwindcss with daisyUI plugin for styling

## Phones

The Android phones are set up using Termux to act as Linux machines.

# Once the project is finalized, benchmarking data will be added to this readme.