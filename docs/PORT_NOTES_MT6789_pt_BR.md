[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | **Português (BR)** | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Notas técnicas: Samsung MT6789

Como funciona por dentro. O uso está no [README](README_pt_BR.md).

## Um `.ko` para vários modelos

- Drivers são achados pelo nome do símbolo.
- O `kopatch` reescreve `vermagic` e CRCs no celular; o que falta vem de `config/extra_crcs.map` ou é resolvido por nome.
- OPP, AVS, potência e térmica podem variar. `patch_em_table()` só muda a frequência do topo e não restaura.

## Testar um aparelho novo

Rode `verify.sh`, confirme `OK` em `cpu_lut_table`, faça dump de `gpu_signed_opp_table` e aplique um passo com `AUTO_APPLY=0` olhando `dmesg` e temperatura.

## Tensão

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

A linha 0 é ignorada e o valor é arredondado para cima em 625. Little vem das linhas 1 e 3 do LUT; big fica no stock pois é do EEM/MCUPM.

## Limites

- Não dá para ajustar a tensão big nem as tabelas USRAM/EEM.
- A térmica stock ainda pode baixar clocks.
- Não deixe `CPU_VOLT_WRITE_ENABLE=1`: o LUT pode corromper até desligar por completo.
- O campo de tensão do LUT (bits 28:12) não foi verificado no código-fonte.

## Cluster abaixo do alvo

Um pedido QoS antigo pode segurar o cluster. O módulo só move os do topo stock antigo (`CPU_GUARD_STALE_TOP=0` desliga, `CPU_GUARD_FORCE_MAX=1` é o modo antigo).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Se tudo parece normal e ainda cai, o limite é do firmware.

## Temproot

Reboot completo tira o root; o soft reboot (`/data/adb/ksud soft-reboot`) mantém root e OC.
