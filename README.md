# Mapa do Falkz

Mapa interativo de colecionáveis e conquistas, em um único mod `.asi`, para as builds de PC que carregam mods da pasta `mods`.

*One `.asi` with an interactive collectibles map and achievements, for the PC builds that load mods from a `mods` folder. The mod is in Portuguese on a Portuguese Windows and in English on any other.*

- **F7** mostra e esconde o mapa. O X também só esconde.
- Lê o seu save e marca sozinho o que você já pegou, quando o jogo salva.
- Aviso na tela quando uma conquista sai, sem tirar o foco do jogo.
- Não altera o jogo: não modifica memória, não troca arquivos e **nunca escreve no save**.

## Instalar

Pela aba **Mods** do launcher da sua build, se ele estiver na lista. Ou à mão: copie `MapaDoFalkz.asi` para a pasta `mods` da build e abra o jogo.

## Bom saber

- A posição ao vivo só aparece em builds que a escrevem no log (hoje, a Mixed).
- As conquistas do próprio jogo só aparecem em builds que as guardam em arquivo ou no log. As do mapa funcionam com o save.
- A primeira abertura baixa os pontos e as imagens do mapa, e o que é preciso para ler o save. Nada seu é enviado.
- A tecla e os seus dados ficam em `%LOCALAPPDATA%\MapaDoFalkz` (`config.ini`, linha `tecla=F7`), os mesmos para todas as builds.
- Em tela cheia exclusiva o mapa e o aviso podem não aparecer por cima: use janela sem borda.
- PengVIn (Linux) usa outro formato de mod e ainda não é atendida.
- Só para o modo história.

Projeto de fã, sem ligação com a Rockstar Games ou a Take-Two. Não traz nenhum arquivo do jogo e não aceita doações.

## Compilar

`cargo build --release --target x86_64-pc-windows-gnu` e renomeie `mapa_do_falkz.dll` para `MapaDoFalkz.asi`.

Licença: GPL-3.0-or-later. Créditos em [NOTICE](NOTICE).
