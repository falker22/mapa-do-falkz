# Mapa do Falkz

Mapa interativo de colecionáveis e conquistas, para as builds de PC que carregam mods da pasta `mods` (um `.asi`) e para o PengVIn no Linux (um `.so`).

*An interactive collectibles map and achievements, for the PC builds that load mods from a `mods` folder (an `.asi`) and for PengVIn on Linux (a `.so`). In Portuguese on a Portuguese system, in English on any other.*

- **F7** mostra e esconde o mapa. O X também só esconde.
- Mostra **onde você está** no mapa, ao vivo.
- Lê o seu save e marca sozinho o que você já pegou, quando o jogo salva.
- Conquistas do jogo, do mapa ou as duas: você escolhe na aba Conquistas, e o aviso na tela segue a escolha.
- Não altera o jogo: só lê da memória a posição do jogador, não troca arquivos e **nunca escreve no save**.

## Baixar

Na página de [versões](https://github.com/falker22/mapa-do-falkz/releases):

| Sistema | Arquivo |
|---|---|
| Windows | `MapaDoFalkz-0.2.0-Windows.zip` |
| Linux (PengVIn) | `MapaDoFalkz-0.2.0-PengVIn-Linux.zip` |

É uma versão de teste: passou nos testes automáticos e em simulação, mas ainda não foi conferida dentro do jogo.

## Instalar

Pela aba **Mods** do launcher da sua build, se ele estiver na lista. Ou à mão:

- **Windows:** copie `MapaDoFalkz.asi` para a pasta `mods` da build e abra o jogo.
- **PengVIn (Linux):** copie a pasta `mapa-do-falkz` para a pasta de mods do PengVIn (normalmente `~/.local/share/PengVIn/mods`) e ligue o mod na aba **Mods** do launcher.

## Bom saber

- A posição ao vivo é da versão 1.0.2.1 do jogo. Em outra versão o mapa funciona sem ela.
- As conquistas do próprio jogo só aparecem em builds que as guardam em arquivo ou no log (PengVIn, Tequila e outras), e por número, sem o nome oficial. As do mapa funcionam com o save.
- A primeira abertura baixa os pontos e as imagens do mapa, e o que é preciso para ler o save. Nada seu é enviado.
- A tecla e os seus dados ficam em `%LOCALAPPDATA%\MapaDoFalkz` (`config.ini`, linha `tecla=F7`), os mesmos para todas as builds. No Linux, em `~/.local/share/MapaDoFalkz`, e a tecla se troca nos atalhos de mods do PengVIn.
- No Windows, em tela cheia exclusiva o mapa e o aviso podem não aparecer por cima: use janela sem borda.
- Só para o modo história.

Projeto de fã, sem ligação com a Rockstar Games ou a Take-Two. Não traz nenhum arquivo do jogo e não aceita doações.

## Compilar

- Windows: `cargo build --release --target x86_64-pc-windows-gnu` e renomeie `mapa_do_falkz.dll` para `MapaDoFalkz.asi`.
- PengVIn: `cargo build --release --lib` e ponha `libmapa_do_falkz.so` na pasta `pengvin/mapa-do-falkz`.

Licença: GPL-3.0-or-later. Créditos em [NOTICE](NOTICE).
