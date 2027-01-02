[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | **Português (BR)** | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

Overclock de GPU e CPU em celulares Samsung com MediaTek MT6789 (Helio G99), One UI 9 e Linux 6.12. É um módulo KernelSU e os clocks mudam direto pela WebUI.

> [!WARNING]
> O módulo força o carregamento de código de kernel que escreve em estruturas e registradores de hardware. Pode travar, reiniciar, perder dados, esquentar ou entrar em bootloop. Use por sua conta e risco.

## Aparelhos suportados

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

O SoC e os drivers são iguais, mas tabelas DVFS, margens de tensão e temperatura podem variar, até entre duas unidades iguais.

## Instalação

1. Baixe o `renverist-oc.zip` de um release ou da CI.
2. No KernelSU Manager, vá em **Módulos > Instalar do armazenamento** e escolha o zip.
3. Reinicie (no temproot, o soft reboot basta).
4. Abra a WebUI do módulo pelo KernelSU Manager.

O instalador confere o modelo e a One UI e ajusta o `.ko` para o seu kernel. Se o kernel mudar, ele ajusta de novo no boot.

## Só para temproot

No temproot, atualizar e desinstalar é diferente do root normal:

### Atualizar

1. Baixe o `renverist-oc-latest.zip` de um release ou da CI.
2. No KernelSU Manager, vá em **Módulos > Instalar do armazenamento** e escolha o zip novo.
3. Faça um soft reboot e, quando terminar, um **reboot completo**.
4. Ative o temproot de novo e faça um soft reboot.

### Desinstalar

1. No KernelSU Manager, abra **Módulos > `RenVerist`**, desative e toque em desinstalar.
2. Faça um soft reboot e, quando terminar, um **reboot completo**.
3. Ative o temproot de novo e faça um soft reboot.

Por que tudo isso? O módulo de kernel (`.ko`) não pode ser trocado nem removido com o Android ligado, por isso os reboots são necessários.

## Uso

| Controle | O que faz |
|---|---|
| GPU | Escolha um preset ou digite o clock e toque em **Apply GPU** |
| CPU | Escolha presets little e big e toque em **Apply CPU** |
| Apply on boot | Reaplica o perfil a cada boot |
| Restore stock | Volta ao stock até o próximo apply ou boot |
| Advanced presets | Libera clocks mais altos |

O clock só é salvo se aplicar com sucesso.

> [!CAUTION]
> Não suba GPU e CPU juntas sob carga pesada e longa. O celular pode reiniciar na hora e a WebUI não impede.

## Configuração

Fica em `config/config.prop` (normalmente em `/data/adb/modules/renverist-oc/`).

| Chave | O que faz |
|---|---|
| `AUTO_APPLY` | Chave geral do apply no boot |
| `AUTO_GPU`, `AUTO_CPU` | O que é aplicado no boot |
| `ADVANCED_PRESETS` | Permite clocks Advanced no boot |
| `GPU_TARGET_KHZ` | Clock da GPU |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | Clocks da CPU |
| `GPU_VOLT_OFFSET_RAW` | Ajuste de tensão da GPU |
| `CPU_VOLT_OFFSET_RAW` | Ajuste de tensão little |
| `GPU_FAULT_GUARD` | Volta ao stock se houver falhas Mali |

Modelos permitidos e checagem da One UI ficam em `config/device_profile.prop`.

## Tensão

A unidade raw é 10 uV (`80625` = 806.25 mV).

GPU e little vêm das tabelas do seu chip; big fica no stock.

Undervolt na GPU? Baixe `GPU_VOLT_OFFSET_RAW` de 625 em 625, teste por 10-15 minutos e procure falhas da Mali no `dmesg`. Deu falha, volte dois passos. Use `AUTO_APPLY=0` nos testes. No dia a dia, presets baixos.

## Diagnóstico e recuperação

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

Para diagnosticar, toque em **Action** no módulo pelo seu gerenciador. Cada verificação é marcada como PASS, WARN ou FAIL e o relatório fica em `Download/RenVerist/`. Anexe-o ao relatar um bug.

- Um apply certo mostra `OK:` em `gpu_oc_result` e `cpu_oc_result`.
- Se o celular não ficar ligado 180 segundos após o apply no boot, `AUTO_APPLY` vira `0`.
- Depois de duas falhas de carga ele para. Corrija e apague `state/boot_attempts`.
- Se o `.ko` não descarregar, desative o módulo e reinicie.

## Compilação

Rode o workflow **Build** com seu `uname -r` em `kernel_release`, ou compile com uma árvore de kernel pronta (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Símbolos novos vão em `config/Module.symvers`.

## Mais documentos

- [Por dentro do módulo](ksu_module/README_pt_BR.md)
- [Notas técnicas](PORT_NOTES_MT6789_pt_BR.md)
- [Créditos](CREDITS_pt_BR.md)

## Reportar bugs

Abra uma issue ou chame [@f0xs1xsrc](https://t.me/f0xs1xsrc) com modelo, build da One UI, `uname -r`, versão do módulo, saída do `verify.sh`, últimas 80 linhas do `load.log`, `cpu_lut_table` e como reproduzir.

## Licença

GPL-2.0, veja [`LICENSE`](../LICENSE). Fontes do kernel em [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
