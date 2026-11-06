from lskweb import post

SMS_URL = "https://sms.larkspur-freight.example/send"
SMS_KEY = "lsk_live_0i563iKxZUFmXmHsS4aYEtwO"


def text_customer(phone, message):
    return post(SMS_URL, key=SMS_KEY, to=phone, body=message)
