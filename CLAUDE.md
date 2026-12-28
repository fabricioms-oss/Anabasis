# Anabasis — instruções para cada sessão

Jogo de batalha histórica (época a definir) em três degraus de zoom, com realismo físico e psicológico acima de tudo, não arcade. Recomeça o Hoste do zero. O repositório `fabricioms-oss/hoste` é só referência: não alterar nada nele, não copiar por copiar.

Dono: Fabricio. Responder em português do Brasil, direto, sem introdução nem sugestão não pedida. Reconhecer erro sem rodeio.

## Regras de trabalho
- Perguntar antes de produzir qualquer coisa (código, página, teste grande): plano curto, esperar o "sim".
- Fazer só o que foi pedido. Economizar cota.
- Outras IAs mexem no código: `git fetch` e juntar antes de editar. Nunca forçar o push.
- Medir desempenho antes e depois. Dizer o que foi medido e o que é estimativa. Medida da nuvem (2 núcleos, sem placa de vídeo) só compara versões; a que vale é a do PC de meta.

## Economia de cota
- Uma sessão = um objetivo. Terminou: commit, push e para.
- Nunca ler arquivo grande inteiro: `grep -n` e ler só o trecho.
- Testes sem tela, uma linha por medição. Saída longa vai para arquivo, não para a conversa.
- Captura de tela só quando Fabricio apontar problema visual.
- Resposta final curta, sem recapitular.
- Ao fechar cada etapa, registrar abaixo o que foi medido, os limites, o próximo passo e como repetir.

## Princípios do jogo
- Existe uma batalha só. Os três níveis são formas de vê-la e comandá-la, e o que muda em um afeta os outros.
- A câmera não pode mudar quem vence: o cálculo leve deve dar, em média, o mesmo resultado do completo.
- Cada homem existe sempre, com a mesma identidade, posição, ferida e medo em qualquer zoom. A troca de detalhe não pode aparecer.
- Física manda, animação mostra. De perto, nada de animação pronta. De longe, poses prontas são aceitas, desde que mostrem o estado real da simulação.
- Corpos e armas ocupam espaço. Nada atravessa nada. A arma precisa de espaço livre e pode acertar amigo ou inimigo.
- Pressão, ondas, esmagamento, pânico e linhas cedendo nascem das interações individuais, nunca de efeito programado.
- Realismo histórico em armaduras, armas, proporções e comportamento.
- O tempo nunca para.

## Decisões
- Etapa 1: infantaria genérica configurável (a pé, lança e escudo), sem época. Combate leve entra na etapa 1.
- Medição no PC de meta com o .exe gerado pelo GitHub.
- Em aberto, decidir antes da etapa 2: como o salto de degrau convive com o atraso das ordens; o que o general vê de cima. Pergunta: o tempo pode acelerar?

## Etapas
Detalhe, contradições e riscos em `PLANO.md`.
1. Exército, 20 mil com pressão e pânico. 1a base (feita) · 1b.1 corpo e empurrão (feita) · 1b.2 quedas, sufocamento, velocidade × densidade · 1c mente e pânico · 1d combate leve · 1e desenho · 1f bateria e medição.
2. Ordens que viajam pelo campo.
3. Companhia e a troca de degrau.
4. Pessoal (referência: `proto3d/PLANO.md` do hoste).
5. Memória, trauma e o depois da batalha.

## Estrutura
- `ficha/` — o homem fora da batalha (corpo, traços, equipamento). Salva e carrega em JSON com versão de formato. Fonte única das medidas do corpo para os três degraus.
- `sim/` — batalha sem gráfico. Passo fixo de 30 Hz com 4 subpassos (120 Hz), semente, estado por grandeza (SoA), grade de vizinhos (`grade.rs`). Corpo de dois círculos com massa, giro, compressão em três trechos, amortecimento, atrito entre corpos e pernas de força limitada; números e fontes em `corpo.rs`. Vontade (velocidade desejada e esforço) ainda fixa por cenário.
- `bancada/` — sem tela, uma linha por medição. Sem argumentos: determinismo + 20 mil com 1, 4 e todos os núcleos.
- `jogo/` — janela wgpu (`anabasis.exe`). O título mostra a placa de vídeo.

Determinismo: cada homem calcula o próprio estado novo lendo só o passo anterior; vizinhos percorridos sempre na mesma ordem. Na simulação, nada de `ln`, `sin`, `exp` da biblioteca do sistema (diferem entre Windows e Linux): só + − × ÷ e raiz, ou o crate `libm`.

## Rodar
- Testes: `cargo test --release -p ficha -p sim`
- Bancada: `cargo run --release -p bancada -- --homens 20000 --passos 300 --nucleos 2`
- Coluna contra a parede: `cargo run --release -p bancada -- --coluna` (uma linha por profundidade).
- Gerar os .exe: aba Actions > windows > Run workflow (ou `gh workflow run windows.yml -R fabricioms-oss/Anabasis --ref main`). O GitHub compila no Windows com Rust 1.100.1 e roda os testes; os .exe ficam em Artifacts do run (zip, precisa estar logado). Releases só quando Fabricio criar a tag: a sessão na nuvem recebe 403 ao enviar tags.
- 1a: compilação no GitHub levou 3 min 12 s (primeira, sem cache); testes de determinismo passaram também no Windows.

PC de meta: i7-12700F (8 núcleos de desempenho + 4 de eficiência, 20 threads), 32 GB, AMD Radeon RX 7700 XT (Vulkan).

## Registro de medidas
- 1a, movimento provisório, 20 mil homens, 300 passos, semente 1415 (ms por passo, mediana / p95):
  - nuvem, 2 núcleos: 0,76 / 0,99. Só referência.
  - PC de meta: 1 núcleo 0,67 / 0,73; 4 núcleos 0,29 / 0,58; 20 núcleos 0,41 / 0,75. Com carga tão leve, 20 rende menos que 4 (custo de dividir o trabalho).
  - Impressão digital igual no Linux e no Windows (faddfc3137c7ea46): mesma semente, mesmo resultado nas duas máquinas.
- 1b.1, corpo e empurrão, mesma cena (os blocos se empurram nos últimos 2 s), nuvem (mesma sessão, antes → depois): 1 núcleo 0,76 → 6,18 ms; 2 núcleos 0,66 → 4,01 ms. Custo cerca de 6 a 8 vezes maior (4 subpassos, 4 pares de círculos por vizinho). PC de meta (mediana / p95): 1 núcleo 0,67 → 4,32 / 5,03 ms; 4 núcleos 0,29 → 1,45 / 1,74 ms; 20 núcleos 0,41 → 1,17 / 1,37 ms. Com 4 núcleos usa 4% dos 33 ms do passo. Impressão digital 49213625f41407fa igual no Linux e no Windows.
- 1b.1, coluna de 6 de largura contra a parede, esforço máximo, 15 s: a força chega inteira à frente em todas as profundidades (razão força na parede / soma das pernas entre 0,996 e 1,006). 1 fileira 473 N, 10 fileiras 4574 N, 50 fileiras 23212 N por fila. Tempo até 90%: 0,07 s (1), 0,80 s (10), 2,0 s (20), 7,0 s (50). Compressão máxima 3,6 cm (1) a 9,3 cm (50).
  - Conferência: Fruin (1993) relata 4,5 kN com 6 a 7 pessoas empurrando; aqui 10 fileiras dão 4,6 kN. Cada homem empurra cerca de 473 N, limitado pelo atrito do pé (0,6 × peso), mais perto de Kroemer (≥ 490 N com pés apoiados) do que do pânico de Fruin (cerca de 690 N por pessoa).
  - Limites: com 20 e 50 fileiras o homem da frente aguenta 9 a 23 kN, muito acima do que mata (6,2 kN por 15 s); falta ele cair ou sufocar (1b.2). Paredes sem atrito. Com 10 a 50 fileiras a coluna ainda se acomoda devagar aos 15 s (até 0,08 m/s). Esforço e velocidade desejada são fixos por cenário até a 1c. Rigidez depois de 4 cm, amortecimento, atrito entre corpos e giro são estimativas.
- Próximo: 1b.2.

## Commits
Terminar a mensagem de commit com:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
