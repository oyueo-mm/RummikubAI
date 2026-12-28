/** The database's secret name, and its rules with that name filled in: node scripts/harness/rules.mjs FILE
 *  Paste FILE into Firebase console > Realtime Database > Rules. It holds the name, so never commit it or print it in a log. */
import fs from 'node:fs';import {createHmac} from 'node:crypto';import {pathToFileURL} from 'node:url';
/** DATABASE_NAME when set (a new name of its own), else derived from WEIGHTS_KEY as it always was. */
export function databaseName(env=process.env){
  if(env.DATABASE_NAME){if(!/^[0-9a-f]{40}$/.test(env.DATABASE_NAME))throw Error('DATABASE_NAME must be 40 hexadecimal digits');return env.DATABASE_NAME;}
  if(!env.WEIGHTS_KEY)throw Error('WEIGHTS_KEY is missing');
  return createHmac('sha256',env.WEIGHTS_KEY).update('cpu counter').digest('hex').slice(0,40);
}
export const rulesFor=(name,text=fs.readFileSync(new URL('../../database.rules.json',import.meta.url),'utf8'))=>text.replaceAll('SECRET_NAME',name);
if(import.meta.url===pathToFileURL(process.argv[1]||'').href){
  if(!process.argv[2])throw Error('Usage: rules.mjs FILE');
  fs.writeFileSync(process.argv[2],rulesFor(databaseName()),{mode:0o600});console.log('Written to '+process.argv[2]);
}
