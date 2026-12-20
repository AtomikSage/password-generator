# -*- coding: utf-8 -*-
"""
Генератор паролей — GUI на Tkinter.
Запуск: двойной клик по файлу или `py password_generator.py`
"""
import secrets
import string
import tkinter as tk
from tkinter import ttk, messagebox

AMBIGUOUS = "l1IoO0"


def generate(length, use_digits, use_symbols, exclude_ambiguous):
    alphabet = string.ascii_letters
    if use_digits:
        alphabet += string.digits
    if use_symbols:
        alphabet += "!@#$%^&*()-_=+"
    if exclude_ambiguous:
        alphabet = "".join(c for c in alphabet if c not in AMBIGUOUS)
    if not alphabet:
        return ""
    return "".join(secrets.choice(alphabet) for _ in range(length))


def strength_label(length, use_digits, use_symbols):
    score = length // 4 + use_digits + use_symbols
    if score <= 2:
        return "Слабый", "#e74c3c"
    if score <= 4:
        return "Средний", "#f39c12"
    return "Надёжный", "#27ae60"


class App(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title("Генератор паролей")
        self.resizable(False, False)

        self.length = tk.IntVar(value=16)
        self.digits = tk.BooleanVar(value=True)
        self.symbols = tk.BooleanVar(value=True)
        self.no_ambiguous = tk.BooleanVar(value=True)

        frm = ttk.Frame(self, padding=12)
        frm.grid()

        ttk.Label(frm, text="Длина пароля:").grid(row=0, column=0, sticky="w")
        ttk.Spinbox(frm, from_=4, to=64, textvariable=self.length, width=5).grid(row=0, column=1, sticky="w")

        ttk.Checkbutton(frm, text="Цифры (0-9)", variable=self.digits).grid(row=1, column=0, columnspan=2, sticky="w")
        ttk.Checkbutton(frm, text="Символы (!@#$...)", variable=self.symbols).grid(row=2, column=0, columnspan=2, sticky="w")
        ttk.Checkbutton(frm, text="Без похожих символов (l,1,I,O,0)", variable=self.no_ambiguous).grid(row=3, column=0, columnspan=2, sticky="w")

        self.result = ttk.Entry(frm, width=40, font=("Consolas", 11))
        self.result.grid(row=4, column=0, columnspan=2, pady=(10, 4))

        self.strength = ttk.Label(frm, text="")
        self.strength.grid(row=5, column=0, columnspan=2)

        btns = ttk.Frame(frm)
        btns.grid(row=6, column=0, columnspan=2, pady=(8, 0))
        ttk.Button(btns, text="Сгенерировать", command=self.on_generate).pack(side="left", padx=4)
        ttk.Button(btns, text="Копировать", command=self.on_copy).pack(side="left", padx=4)

        self.on_generate()

    def on_generate(self):
        pwd = generate(self.length.get(), self.digits.get(), self.symbols.get(), self.no_ambiguous.get())
        self.result.delete(0, "end")
        self.result.insert(0, pwd)
        text, color = strength_label(self.length.get(), self.digits.get(), self.symbols.get())
        self.strength.config(text=f"Надёжность: {text}", foreground=color)

    def on_copy(self):
        pwd = self.result.get()
        if not pwd:
            messagebox.showwarning("Пусто", "Сначала сгенерируйте пароль")
            return
        self.clipboard_clear()
        self.clipboard_append(pwd)
        self.strength.config(text=self.strength.cget("text") + "  ✓ Скопировано")


if __name__ == "__main__":
    App().mainloop()
