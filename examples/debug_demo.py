"""A small program for trying the step debugger."""

def greet(who):
    message = "Hello, " + who
    print(message)
    return message


for person in ["Ada", "Grace"]:
    text = greet(person)
    print(text.upper())
