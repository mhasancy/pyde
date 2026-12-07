"""Guess the number the computer picked.

Press F5 and type your guesses in the Shell below. When the game ends, type
`secret` at the >>> prompt to see the number again.
"""

import random

secret = random.randint(1, 100)
tries = 0
print("I am thinking of a number from 1 to 100.")

while True:
    guess = int(input("Your guess: "))
    tries = tries + 1
    if guess < secret:
        print("Higher.")
    elif guess > secret:
        print("Lower.")
    else:
        print("Yes, it was", secret, "- you needed", tries, "tries.")
        break
