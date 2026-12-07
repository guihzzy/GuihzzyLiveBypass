import { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";

interface GuideCarouselProps {
  onClose: () => void;
}

const SLIDES = [
  {
    eyebrow: "A IDEIA",
    title: "Só o Discord muda de país",
    body: (
      <>
        O Discord bloqueia o Go Live e a câmera pelo IP de quem está no Brasil.
        O <strong className="text-white">GuihzzyLiveBypass</strong> faz só o
        Discord sair por um servidor de outro país, e o resto do seu computador
        continua igual.
      </>
    ),
  },
  {
    eyebrow: "PASSO 1",
    title: "Escolha a conexão e a rota",
    body: (
      <>
        Entre com sua conta Proton (a grátis já serve) ou importe um arquivo
        WireGuard{" "}
        <code className="rounded bg-purple-500/15 px-1 py-0.5 font-mono text-purple-300">
          .conf
        </code>{" "}
        seu. Em <strong className="text-white">Otimizar</strong> o app mede
        latência e carga em paralelo para achar a melhor rota.
      </>
    ),
  },
  {
    eyebrow: "PASSO 2",
    title: "Clique em Ativar",
    body: (
      <>
        O app reinicia o Discord se ele já estiver aberto, liga o túnel só para
        ele, confere a rota e abre o Discord de novo já dentro do túnel. Se o
        Windows pedir permissão de administrador (UAC), é só aceitar.
      </>
    ),
  },
  {
    eyebrow: "ENQUANTO ESTIVER ATIVO",
    title: "O resto do PC nem percebe",
    body: (
      <>
        Navegador, jogos e outros apps continuam na sua internet normal, sem
        perder velocidade. Se a rota Proton grátis cair, a troca automática muda
        de servidor sem fechar o Discord.
      </>
    ),
  },
  {
    eyebrow: "PARA DESLIGAR",
    title: "Desativar ou sair",
    body: (
      <>
        Ao desativar, o Discord aberto segue no túnel até você fechar ele;
        depois a rede volta ao normal.
        <br />
        <br />
        Fechar a janela só esconde o app na bandeja, perto do relógio. Para
        desligar tudo na hora, use <strong className="text-white">Sair</strong>{" "}
        no ícone de lá.
      </>
    ),
  },
  {
    eyebrow: "SE ALGO DER ERRADO",
    title: "Duas saídas rápidas",
    body: (
      <>
        Stream travando costuma ser servidor grátis lotado. Tente{" "}
        <strong className="text-white">Otimizar</strong> ou use um{" "}
        <code className="rounded bg-purple-500/15 px-1 py-0.5 font-mono text-purple-300">
          .conf
        </code>{" "}
        próprio, que não é dividido com ninguém.
        <br />
        <br />
        Se a internet parar depois de usar o app, use o botão{" "}
        <strong className="text-white">Restaurar internet</strong> na tela
        principal.
      </>
    ),
  },
];

export function GuideCarousel({ onClose }: GuideCarouselProps) {
  const [step, setStep] = useState(0);
  const current = SLIDES[step];
  const isLast = step === SLIDES.length - 1;

  return (
    <div className="space-y-4">
      {/* Animated split-tunnel flow diagram */}
      <div className="rounded-2xl border border-purple-500/20 bg-[#07050C] p-4">
        <div className="grid grid-cols-[auto_1fr_auto] items-center gap-3">
          {/* Left box: SEU PC */}
          <div className="rounded-xl border border-purple-500/20 bg-[#0E0A17] px-3 py-2.5 text-center">
            <p className="mb-2 text-[9px] font-bold tracking-[0.16em] text-zinc-500">
              SEU PC
            </p>
            <div className="space-y-2">
              <div className="rounded-lg border border-purple-400/70 bg-purple-600/15 px-3 py-1.5 text-[11px] font-bold text-white shadow-[0_0_16px_rgba(168,85,247,0.3)]">
                Discord
              </div>
              <div className="rounded-lg border border-white/10 bg-[#120E1C] px-3 py-1.5 text-[11px] font-medium text-zinc-300">
                Outros apps
              </div>
            </div>
          </div>

          {/* Middle animated lanes */}
          <div className="flex flex-col gap-3.5 py-2">
            {/* Discord tunnel lane */}
            <div className="space-y-1">
              <p className="text-center text-[10px] font-semibold text-purple-300">
                túnel só pro Discord
              </p>
              <div className="relative flex h-6 items-center overflow-hidden rounded-full border border-purple-500/35 bg-purple-950/35 px-2">
                <div className="h-[1.5px] w-full border-t border-dashed border-purple-400/60" />
                {[0, 0.7, 1.4].map((delay) => (
                  <motion.span
                    key={delay}
                    initial={{ x: "-10%", opacity: 0 }}
                    animate={{ x: "110%", opacity: [0, 1, 1, 0] }}
                    transition={{
                      duration: 2.1,
                      repeat: Infinity,
                      delay,
                      ease: "linear",
                    }}
                    className="absolute left-0 h-2 w-2 rounded-full bg-purple-400 shadow-[0_0_10px_#c084fc]"
                  />
                ))}
              </div>
            </div>

            {/* Direct internet lane */}
            <div className="space-y-1">
              <p className="text-center text-[10px] font-medium text-zinc-500">
                direto, sem túnel
              </p>
              <div className="relative flex h-4 items-center overflow-hidden px-1">
                <div className="h-[1.5px] w-full border-t border-dashed border-zinc-700" />
                {[0.2, 1.3].map((delay) => (
                  <motion.span
                    key={delay}
                    initial={{ x: "-10%", opacity: 0 }}
                    animate={{ x: "110%", opacity: [0, 0.7, 0.7, 0] }}
                    transition={{
                      duration: 2.5,
                      repeat: Infinity,
                      delay,
                      ease: "linear",
                    }}
                    className="absolute left-0 h-1.5 w-1.5 rounded-full bg-zinc-500"
                  />
                ))}
              </div>
            </div>
          </div>

          {/* Right box: Servidor VPN & Internet */}
          <div className="flex flex-col gap-2 pt-3 text-center">
            <div className="rounded-xl border border-purple-400/75 bg-purple-600/15 px-3 py-1.5 shadow-[0_0_18px_rgba(168,85,247,0.3)]">
              <p className="text-[11px] font-bold text-white">Servidor</p>
              <p className="text-[10px] font-semibold text-purple-300">VPN</p>
            </div>
            <div className="rounded-xl border border-white/10 bg-[#120E1C] px-3 py-2 text-[11px] font-semibold text-zinc-200">
              Internet
            </div>
          </div>
        </div>
      </div>

      {/* Step copy */}
      <div className="min-h-[126px]">
        <AnimatePresence mode="wait">
          <motion.div
            key={step}
            initial={{ opacity: 0, x: 10 }}
            animate={{ opacity: 1, x: 0 }}
            exit={{ opacity: 0, x: -10 }}
            transition={{ duration: 0.16 }}
            className="space-y-2"
          >
            <p className="text-[10px] font-bold uppercase tracking-[0.18em] text-purple-400">
              {current.eyebrow}
            </p>
            <h4 className="text-base font-bold text-white">{current.title}</h4>
            <p className="text-xs leading-relaxed text-zinc-300">
              {current.body}
            </p>
          </motion.div>
        </AnimatePresence>
      </div>

      {/* Footer navigation */}
      <div className="flex items-center justify-between pt-2">
        <div className="flex items-center gap-1.5">
          {SLIDES.map((_, idx) => (
            <button
              key={idx}
              type="button"
              onClick={() => setStep(idx)}
              aria-label={`Passo ${idx + 1}`}
              className={`h-2 rounded-full transition-all ${
                idx === step
                  ? "w-4 bg-purple-400 shadow-[0_0_8px_#c084fc]"
                  : "w-2 bg-purple-900/60 hover:bg-purple-700"
              }`}
            />
          ))}
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={step === 0}
            onClick={() => setStep((s) => Math.max(0, s - 1))}
            className="rounded-xl border border-purple-500/20 bg-[#0D0916] px-4 py-2 text-xs font-semibold text-zinc-300 transition hover:border-purple-400/40 hover:text-white disabled:cursor-not-allowed disabled:opacity-40"
          >
            Voltar
          </button>
          <button
            type="button"
            onClick={() => {
              if (isLast) {
                onClose();
              } else {
                setStep((s) => Math.min(SLIDES.length - 1, s + 1));
              }
            }}
            className="rounded-xl bg-gradient-to-r from-purple-600 via-violet-600 to-fuchsia-600 px-5 py-2 text-xs font-semibold text-white shadow-[0_0_20px_rgba(147,51,234,0.38)] transition hover:brightness-110"
          >
            {isLast ? "Entendi" : "Próximo"}
          </button>
        </div>
      </div>
    </div>
  );
}
