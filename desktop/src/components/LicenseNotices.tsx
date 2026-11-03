import React from "react";

const inlineText = (text: string) => text.split(/(`[^`]+`)/g).map((part, index) =>
  part.startsWith("`") ? <code key={index}>{part.slice(1, -1)}</code> : part
);

/** Renderiza los títulos, listas, párrafos y código de los avisos locales. */
export const LicenseNotices: React.FC<{ text: string }> = ({ text }) => (
  <div className="license-notices">
    {text.trim().split(/\r?\n\s*\r?\n/).map((block, index) => {
      if (block.startsWith("# ")) return <h4 key={index}>{block.slice(2)}</h4>;
      if (block.startsWith("- ")) return (
        <ul key={index}>{block.split(/\r?\n(?=- )/).map((item, itemIndex) => (
          <li key={itemIndex}>{inlineText(item.slice(2))}</li>
        ))}</ul>
      );
      return <p key={index}>{inlineText(block)}</p>;
    })}
  </div>
);
