import requests
import os
import config

class Notifier:
    def __init__(self, bot_token=None, chat_id=None):
        self.bot_token = bot_token or config.TELEGRAM_BOT_TOKEN
        self.chat_id = chat_id or config.TELEGRAM_CHAT_ID
        self.base_url = f"https://api.telegram.org/bot{self.bot_token}"

    def send_message(self, text, parse_mode="Markdown"):
        """Sends a text message to the configured Telegram chat."""
        if not self.bot_token or not self.chat_id or self.bot_token == "YOUR_BOT_TOKEN":
            print(f"[Notifier MOCK] Send message: {text}")
            return None

        url = f"{self.base_url}/sendMessage"
        payload = {
            "chat_id": self.chat_id,
            "text": text,
            "parse_mode": parse_mode
        }
        try:
            response = requests.post(url, json=payload)
            response.raise_for_status()
            return response.json()
        except requests.exceptions.RequestException as e:
            print(f"Error sending telegram message: {e}")
            return None

    def send_image(self, image_path, caption=""):
        """Sends an image to the configured Telegram chat."""
        if not self.bot_token or not self.chat_id or self.bot_token == "YOUR_BOT_TOKEN":
            print(f"[Notifier MOCK] Send image {image_path} with caption: {caption}")
            return None

        if not os.path.exists(image_path):
            print(f"Error: Image {image_path} does not exist.")
            return None

        url = f"{self.base_url}/sendPhoto"
        try:
            with open(image_path, "rb") as image_file:
                files = {"photo": image_file}
                data = {"chat_id": self.chat_id, "caption": caption, "parse_mode": "Markdown"}
                response = requests.post(url, data=data, files=files)
                response.raise_for_status()
                return response.json()
        except requests.exceptions.RequestException as e:
            print(f"Error sending telegram image: {e}")
            return None
