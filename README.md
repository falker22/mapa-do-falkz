# Mapa do Falkz

Mapa interativo de colecionáveis e conquistas, para as builds de PC que carregam mods da pasta `mods` (um `.asi`) e para o PengVIn no Linux (um `.so`).

*An interactive collectibles map and achievements, for the PC builds that load mods from a `mods` folder (an `.asi`) and for PengVIn on Linux (a `.so`). In Portuguese on a Portuguese system, in English on any other.*

- **F7** mostra e esconde o mapa. O X também só esconde.
- Mostra **onde você está** no mapa, ao vivo.
- Lê o seu save e marca sozinho o que você já pegou, quando o jogo salva.
- Conquistas do jogo, do mapa ou as duas: você escolhe na aba Conquistas, e o aviso na tela segue a escolha.
- Não altera o jogo: só lê da memória a posição do jogador, não troca arquivos e **nunca escreve no save**.

## Baixar

| Sistema | Arquivo |
|---|---|
| Windows | [MapaDoFalkz-0.2.0-Windows.zip](https://github.com/falker22/mapa-do-falkz/releases/download/v0.2.0/MapaDoFalkz-0.2.0-Windows.zip) |
| Linux (PengVIn) | [MapaDoFalkz-0.2.0-PengVIn-Linux.zip](https://github.com/falker22/mapa-do-falkz/releases/download/v0.2.0/MapaDoFalkz-0.2.0-PengVIn-Linux.zip) |

É uma versão de teste: passou nos testes automáticos e em simulação, mas ainda não foi conferida dentro do jogo.

## Como instalar

Baixe só o arquivo da tabela acima. O botão verde **Code** traz o código-fonte, que não funciona como mod.

### Windows

1. Feche o jogo e extraia o zip.
2. Abra a pasta da sua build, onde fica o programa dela (`clancy.exe`, `vodka.exe`, `tequila.exe`...). Se não existir uma pasta `mods` ali, crie.
3. Copie `MapaDoFalkz.asi`, que está na pasta `mods` do zip, para dentro dela. Fica assim:

   ```
   pasta da build\
     clancy.exe
     mods\
       MapaDoFalkz.asi
   ```

4. No launcher, abra a aba **Mods** e veja se os mods e o `MapaDoFalkz.asi` estão ligados. Na VODKA, **Mods → Folders → Open folder** abre a pasta certa. Na Jaxe, ligue **Mods → Mods (mods folder)**.
5. Abra o jogo, carregue o seu save e aperte **F7**.

### Linux (PengVIn)

1. Feche o jogo e extraia o zip.
2. Copie a pasta `mapa-do-falkz` inteira para a pasta de mods do PengVIn, normalmente `~/.local/share/PengVIn/mods`:

   ```bash
   mkdir -p ~/.local/share/PengVIn/mods && cp -r mapa-do-falkz ~/.local/share/PengVIn/mods/
   ```

3. No launcher do PengVIn, abra **Mods** e ligue o **Mapa do Falkz**. Todo mod novo começa desligado.
4. Abra o jogo, carregue o seu save e aperte **F7**.

Precisa de glibc 2.39 ou mais nova (veja com `ldd --version`).

### Na primeira vez

Fique conectado à internet: o mapa baixa os pontos e as imagens. Os itens que você já pegou aparecem marcados depois que o jogo salvar.

### Não apareceu?

- **Windows:** use o jogo em janela sem borda. Em tela cheia exclusiva o mapa pode ficar escondido.
- Confira se o arquivo está direto na pasta `mods`, e não em `mods\mods`.
- **Outro programa usa o F7** (o multiplayer da Jaxe usa): no Windows, troque a linha `tecla=F7` em `%LOCALAPPDATA%\MapaDoFalkz\config.ini` e abra o jogo de novo. No PengVIn, troque nos atalhos de mods do launcher.
- Ainda não foi? [Abra uma issue](https://github.com/falker22/mapa-do-falkz/issues) dizendo qual build e versão você usa.

### Atualizar ou remover

Com o jogo fechado, troque o arquivo (ou a pasta, no PengVIn) pelo novo, ou apague para remover. O seu save não é alterado.

<details>
<summary><b>How to install (English)</b></summary>

**Windows:** close the game, extract the zip and copy `MapaDoFalkz.asi` into the `mods` folder beside your build's program (create the folder if it is missing). Check in the launcher's **Mods** tab that it is on, start the game, load your save and press **F7**.

**Linux (PengVIn):** close the game, extract the zip and copy the whole `mapa-do-falkz` folder into `~/.local/share/PengVIn/mods`. Turn it on in the launcher's **Mods** tab (new mods start off), start the game, load your save and press **F7**. Needs glibc 2.39 or newer.

The first opening downloads the map, so stay online. On Windows use a borderless window. To change the key, edit `tecla=F7` in `%LOCALAPPDATA%\MapaDoFalkz\config.ini`.

</details>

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
