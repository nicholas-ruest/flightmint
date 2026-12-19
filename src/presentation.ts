export function percent(value:number):string{return `${Math.round(Math.max(0,Math.min(1,value))*100)}%`}
export function shortReceipt(value:string):string{return value.length>=12?value.slice(0,12):"pending"}
export function minutes(value:number):string{return `${Math.max(0,Math.round(value))}m`}
