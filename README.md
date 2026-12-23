# BootDucky
A white hat (ethical) password injection software.
Given the amount of passwords and the size of them, I have decided to make this as an Arduino/Raspberry Pi project, a credit-card sized injection software. It works by rust `enigo` crates and uses the `iced` crate for the frontend window.

## Security
If this turns into a hardware project, this is a guarantee that safety is in your hands.
The way it works is that a JSON carries the passwords, and (as an added layer of security) each of those passwords have a unique PIN, so that, in the most extreme cases, someone figures out one password, they can't find the other ones.
Here is an example of the passwords.JSON that would contain your passwords:
```
{
  "pin": "4231",
  "passwords": {
    [
      "Password 1": "password_1",
      "PIN": "1234"
    ],
    [
      "Password 2": "password_2",
      "PIN": "4321"
    ]
  }
}
```

## Installation Instructions
There are none currently.

### Thanks for reading! :3
