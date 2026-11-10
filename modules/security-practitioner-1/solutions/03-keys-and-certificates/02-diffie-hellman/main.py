# Teaching numbers only, never secure: real key exchanges use
# numbers hundreds of digits long.
p = 23
g = 5

# Each side's secret. Neither is ever sent.
larkspur_secret = 6
hollin_secret = 15

# Your code:
# 1. larkspur_public and hollin_public, each worked out with pow.
# 2. larkspur_key, from Hollin's public value and Larkspur's secret;
#    hollin_key, from Larkspur's public value and Hollin's secret.
# 3. Print the shared key, once.
larkspur_public = pow(g, larkspur_secret, p)
hollin_public = pow(g, hollin_secret, p)

larkspur_key = pow(hollin_public, larkspur_secret, p)
hollin_key = pow(larkspur_public, hollin_secret, p)

print(larkspur_key)
