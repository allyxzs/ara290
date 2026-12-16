# ARA 290 — Privacidade em Comunidades
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara290 demo

serve: build
	./bin/ara290 serve

grafico: build
	./bin/ara290 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara290 grafico /tmp/ara290-grafico-check.svg
	diff assets/grafico.svg /tmp/ara290-grafico-check.svg
	./bin/ara290 demo > /dev/null
	./bin/ara290 avaliar exemplo/compartilhamentos.json > /dev/null

clean:
	cargo clean
