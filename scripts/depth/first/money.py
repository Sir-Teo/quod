"""Money over time, prices, shares, wages and taxes."""
import math
from statistics import NormalDist
from make import *

m2 = lambda v: f'{float(v):.2f}'
N = NormalDist().cdf
pay = lambda p, i, n: p*i/(1 - (1 + i)**-n)
topic('saving and borrowing')
says('2500 at 3.5% for 8 years, compounded yearly', m2(2500*1.035**8), 'python')
says('2500 at 3.5% for 8 years, compounded monthly', m2(2500*(1 + .035/12)**96), 'python')
says('simple interest on 900 at 4% for 30 months', '90')
says('monthly payment for a loan of 180000 at 3.6% over 25 years', m2(pay(180000, .003, 300)), 'python')
says('how much is left of a loan of 180000 at 3.6% over 25 years after 10 years', '~' + m2(180000*1.003**120 - pay(180000, .003, 300)*(1.003**120 - 1)/.003), 'python')
says('interest rate to double money in 9 years', '8.006 % || 8.01 % || 0.08006', 'python'); assert abs(2**(1/9) - 1.08006) < 1e-5
says('how long to turn 1000 into 1500 at 5%', '8.31', 'python'); assert abs(math.log(1.5)/math.log(1.05) - 8.310) < 1e-3
says('effective rate of 6% compounded monthly', '6.168 % || 0.06168 || 6.1678', 'python')
says('100 a month for 20 years at 4%', '~' + m2(100*((1 + .04/12)**240 - 1)/(.04/12)), 'python')
close('TimeValue[2500, 0.035, 8]', mp.mpf(2500)*mp.mpf('1.035')**8)
exact('TimeValue[1331, 1/10, -3]', 1000, 'hand')
close('TimeValue[Annuity[1000, 10], 0.05, 0]', mp.mpf(1000)*(1 - mp.mpf('1.05')**-10)/mp.mpf('.05'))
close('TimeValue[Annuity[200, 6, 1/12], EffectiveInterest[0.06, 1/12], 6]', mp.mpf(200)*(mp.mpf('1.005')**72 - 1)/mp.mpf('.005'))
exact('TimeValue[Cashflow[{-100, 60, 72}], 1/5, 0]', 0, 'hand')
says('net present value of -1000, 400, 400, 400 at 8%', m2(-1000 + sum(400/1.08**i for i in (1, 2, 3))), 'python')
says('internal rate of return of -1000, 500, 400, 300', '10.65 % || 0.1065', 'python'); assert abs(-1000 + 500/1.10652 + 400/1.10652**2 + 300/1.10652**3) < .05
close('FinancialBond[{"FaceValue" -> 1000, "Coupon" -> 0.05, "Maturity" -> 10, "CouponInterval" -> 1}, {"InterestRate" -> 0.04, "Settlement" -> 0}]', mp.fsum(50/mp.mpf('1.04')**i for i in range(1, 11)) + 1000/mp.mpf('1.04')**10)
says('price of a bond with face value 1000, 5% coupon, 10 years, yield 4%', m2(sum(50/1.04**i for i in range(1, 11)) + 1000/1.04**10), 'python')
topic('options and shares')
s, k, v, i, T = 50, 52, .3, .04, .5
d1 = (math.log(s/k) + (i + v*v/2)*T)/v/math.sqrt(T); call = s*N(d1) - k*math.exp(-i*T)*N(d1 - v*math.sqrt(T))
close('FinancialDerivative[{"European", "Call"}, {"StrikePrice" -> 52, "Expiration" -> 0.5}, {"InterestRate" -> 0.04, "Volatility" -> 0.3, "CurrentPrice" -> 50}]', mp.mpf(call), 'python')
says('black scholes call, price 50, strike 52, volatility 30%, rate 4%, half a year', m2(call), 'python')
refuse('share price of a company tomorrow', 'law')
says('average cost of 10 shares at 20 and 30 shares at 28', '26')
says('bought at 80 sold at 92, gain in percent', '15 %')
topic('prices')
says('which is the better buy, 750 g for 4.20 or 1.2 kg for 6.36', '1.2 kg || second', 'python'); assert 6.36/1.2 < 4.2/.75
says('price per kg of 350 g for 2.80', '8')
says('25% off 64 and then another 10% off', '43.2')
says('price before 19% tax if it is 238 with tax', '200')
says('19% tax on 45', '8.55')
says('what was the price before a 20% discount if it is now 60', '75')
says('split a bill of 86 with 15% tip between 4', m2(86*1.15/4) + ' || 24.73', 'python')
says('margin of a thing bought for 40 and sold for 64', '37.5 %')
says('break even with fixed costs 1200, price 25, cost 15 each', '120')
says('hourly wage of 22 at 37.5 hours a week, per year', '42900', 'hand')
says('what does a 2000 watt heater cost for 5 hours at 0.32 per kWh', '3.2')
says('fuel for 340 km at 6.5 l/100km and 1.75 per litre', '38.68 || 38.675')
topic('money of countries and years')
says('currency of Norway', 'krone', 'source')
says('3000 yen in euros', 'eur || €', 'source')
says('100 dollars in 1980 worth in 2020 in the us', '~314', 'source')
says('which countries use the euro', 'germany & croatia & finland', 'source')
says('gdp per person of Norway', 'usd || $ || dollar', 'source')
