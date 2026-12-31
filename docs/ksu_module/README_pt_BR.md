[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | **Português (BR)** | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# Por dentro do módulo

O `.ko` vem sem patch e é ajustado no celular. O uso está no [README](../README_pt_BR.md).

## Estrutura

| Caminho | O que faz |
|---|---|
| `customize.sh` | Checa o aparelho, ajusta e migra a config |
| `service.sh` | Carrega no boot |
| `uninstall.sh` | Restaura o stock e limpa |
| `scripts/apply_oc.sh`, `restore_oc.sh` | Aplica ou reverte clocks |
| `scripts/gpu_auto_volt` | Calcula a tensão da GPU |
| `scripts/oc_lib.sh` | Variáveis e funções comuns |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | Diagnóstico |
| `config/` | Ajustes, aparelhos permitidos, CRCs extras |
| `system/bin/kopatch` | Ajusta CRC e `vermagic` |
| `webroot/`, `state/` | WebUI, estado e logs |

## Instalação e boot

1. Confere modelo e One UI, junta CRCs dos módulos do fabricante e `extra_crcs.map` e ajusta.
2. Descarrega versões antigas se der, desativa pastas duplicadas e migra ajustes (menos limites de segurança).
3. No boot: confere, ajusta de novo se o kernel mudou, carrega (até duas falhas) e aplica se `AUTO_APPLY=1`.

## Como aplica

A GPU sobe de 100 em 100 MHz. A CPU é arredondada para baixo em 50 MHz e cada passo grava clock e tensão little juntos. Há tetos fixos.

## Uso manual

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Compatibilidade

CRC certo não garante que as structs do kernel batam. Tenha um jeito de recuperar.
