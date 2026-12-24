<!-- pdf2md:added -->
[← Lecture 9 Notes](12a-lecture-9-notes.md) · [Contents](00-contents.md) · [Lecture 10: transcript](13-lecture-10-time-ordered-correlation-functions-in-field-theory.md) · [Lecture 11 Notes →](14a-lecture-11-notes.md)

---

# Lecture 10 Notes

<sup>Lecture 10 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=PjOoLqEy1Vs), the text between them is rewritten from the [transcript](13-lecture-10-time-ordered-correlation-functions-in-field-theory.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-10-mar-8-2023"></a>Lecture 10 (Mar. 8, 2023)

_Time-ordered correlation functions in field theory: generating functionals, the harmonic oscillator as an example, the Feynman propagator from the path integral, Wick's theorem, the generalization to field theory, a first look at interacting theories._

<a id="s-10-1"></a>

## 10.1 Recap: Correlation Functions from the Path Integral

<sup>[▶ 0:11](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=11s)</sup>

Last time, we discussed how to calculate, using the path integral, the vacuum correlation functions of a time-ordered product in a single-particle theory,

<a id="eq-10.1"></a>

```math
G_{n} ( t_{1} , \ldots , t_{n} ) = \langle 0 | \, T \big( \underbrace{\hat{x} ( t_{1} ) \cdots \hat{x} ( t_{n} )}_{X} \big) \, | 0 \rangle \qquad \text{(10.1)}
```

in the theory with Lagrangian

<a id="eq-10.2"></a>

```math
L = \frac{1}{2} m \dot{x}^{2} - V ( x ) . \qquad \text{(10.2)}
```

We derived a beautiful formula: $`G_{n}`$ is the ratio of two path integrals,

<a id="eq-10.3"></a>

```math
G_{n} = \frac{\int Dx ( t ) \; X \, e^{i S_{\epsilon} [ x ( t ) ]}}{\int Dx ( t ) \; e^{i S_{\epsilon} [ x ( t ) ]}} , \qquad \text{(10.3)}
```

where $`X`$ stands for the product marked in [(10.1)](#eq-10.1), now of the ordinary functions $`x ( t_{1} ) \cdots x ( t_{n} )`$. The upper and lower limits are not written. It is understood that in both path integrals the time runs from $`- \infty`$ to $`+ \infty`$, and that the value of $`x`$ at both ends can be chosen to be zero:

<a id="eq-10.4"></a>

```math
x ( + \infty ) = x ( - \infty ) = 0 . \qquad \text{(10.4)}
```

There is a slight subtlety in the action. In deriving the path integral we had to give the Hamiltonian a small imaginary part,

<a id="eq-10.5"></a>

```math
H \to H ( 1 - i \epsilon ) , \qquad \epsilon \to 0 , \qquad \text{(10.5)}
```

and this also affects the action, which therefore has a small dependence on $`\epsilon`$; this is the subscript of $`S_{\epsilon}`$ in [(10.3)](#eq-10.3). At the end of the day, after the calculation has been done, we set $`\epsilon \to 0`$. Whenever we write $`\epsilon`$, it is assumed to be an infinitesimal positive number.

<a id="s-10-2"></a>

## 10.2 Generating Functionals

<sup>[▶ 3:51](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=231s)</sup>

In principle, [(10.3)](#eq-10.3) lets us calculate any $`n`$-point function. In practice we often need the correlation functions for different $`n`$: sometimes we are interested in $`n = 2`$, sometimes in $`n = 3`$, $`4`$, and so on. Rather than calculating the $`G_{n}`$ one by one, there is a nice trick, the technique of the **generating functional**, which we started to talk about at the end of the last lecture.

**10.2.1 A One-Dimensional Example**

The basic idea is easily understood in a one-dimensional example. Suppose we are interested in the integral

<a id="eq-10.6"></a>

```math
Z_{n} = \int dx \; e^{i \lambda f ( x )} \, x^{n} \qquad \text{(10.6)}
```

for different values of the integer $`n`$. Then it is more convenient to consider the integral

<a id="eq-10.7"></a>

```math
Z ( a ) = \int dx \; e^{i \lambda f ( x ) + i x a} . \qquad \text{(10.7)}
```

(The $`i`$ in the new term is there only so that the integral can be defined when $`x`$ runs from $`- \infty`$ to $`+ \infty`$, a range we have not specified. Depending on the circumstances it is not needed: if $`x`$ runs from $`0`$ to $`\infty`$, a real, decaying exponent does as well.)

The benefit of $`Z ( a )`$ is this. A derivative with respect to $`a`$ brings down a factor of $`x`$; two derivatives bring down $`x^{2}`$; $`n`$ derivatives bring down $`x^{n}`$. In the end we set $`a = 0`$, which gets rid of the extra exponential, since the integral [(10.6)](#eq-10.6) has none:

<a id="eq-10.8"></a>

```math
Z_{n} = \frac{1}{i^{n}} \, \frac{\partial^{n} Z ( a )}{\partial a^{n}} \bigg|_{a = 0} . \qquad \text{(10.8)}
```

So if we know how to compute $`Z ( a )`$, we only need to take derivatives to find $`Z_{n}`$, and taking derivatives is much easier than doing integrals. In other words, if we expand $`Z ( a )`$ in a power series in $`a`$, the $`Z_{n}`$ are the coefficients of $`a^{n}`$:

<a id="eq-10.9"></a>

```math
Z ( a ) = \sum_{n = 0}^{\infty} \frac{i^{n}}{n !} \, Z_{n} \, a^{n} . \qquad \text{(10.9)}
```

We call $`Z ( a )`$ the **generating function**.

**10.2.2 The Generating Functional**

<sup>[▶ 8:09](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=489s)</sup>

The same idea applies to [(10.3)](#eq-10.3). There we had a one-dimensional integral; here we have a functional integral, so the generating function becomes a generating functional. The analog of $`a`$ is an object $`J ( t )`$: it is a function, because $`x`$ is now a function. We introduce the path integral

<a id="eq-10.10"></a>

```math
Z [ J ( t ) ] = \int Dx ( t ) \; e^{i S [ x ( t ) ] + i \int dt' \, J ( t' ) \, x ( t' )} . \qquad \text{(10.10)}
```

From now on, when no range is written, one should always keep in mind that the range is from $`- \infty`$ to $`+ \infty`$, with the boundary values zero. The new term is the generalization of the term $`i x a`$ in [(10.7)](#eq-10.7). Think of $`t`$ as just an index: imagine that there are many $`x`$'s and many $`a`$'s, and sum over them. Here the sum is the integral over $`t`$.

Now a functional derivative with respect to $`J ( t )`$ brings down a factor of $`x ( t )`$. To see it explicitly, recall the rule for functional derivatives,

<a id="eq-10.11"></a>

```math
\frac{\delta J ( t' )}{\delta J ( t )} = \delta ( t - t' ) . \qquad \text{(10.11)}
```

(This is why the integration variable in [(10.10)](#eq-10.10) is called $`t'`$.) The derivative acts on the source term in the exponent, and the delta function gets rid of the integral there:

<a id="eq-10.12"></a>

```math
\frac{\delta Z [ J ]}{\delta J ( t )} = i \int Dx \; x ( t ) \, e^{i S + i \int J x} , \qquad \text{(10.12)}
```

in a simplified notation, to save effort: $`\int J x`$ stands for the integral $`\int dt' \, J ( t' ) \, x ( t' )`$. We also introduce

<a id="eq-10.13"></a>

```math
Z_{0} \equiv Z [ J = 0 ] = \int Dx \; e^{i S} , \qquad \text{(10.13)}
```

which is just the original integral, the denominator of [(10.3)](#eq-10.3). Comparing [(10.12)](#eq-10.12) at $`J = 0`$ with [(10.3)](#eq-10.3), we immediately conclude that the one-point function is

<a id="eq-10.14"></a>

```math
\langle 0 | \hat{x} ( t ) | 0 \rangle = \frac{1}{i} \, \frac{1}{Z_{0}} \, \frac{\delta Z [ J ]}{\delta J ( t )} \bigg|_{J ( t ) = 0} . \qquad \text{(10.14)}
```

As in the one-dimensional example, the derivative brings down a factor of $`x ( t )`$, and setting $`J = 0`$ leaves the integral with $`x ( t )`$ in it. The generalization is immediate. For the $`n`$-point function we take $`n`$ derivatives:

<a id="eq-10.15"></a>

```math
G_{n} = \frac{1}{i^{n}} \, \frac{1}{Z_{0}} \, \frac{\delta^{n} Z [ J ]}{\delta J ( t_{1} ) \cdots \delta J ( t_{n} )} \bigg|_{J = 0} . \qquad \text{(10.15)}
```

The time variables of the derivatives are those in the definition [(10.1)](#eq-10.1), and we always have to divide by $`Z_{0}`$. If we know how to compute $`Z [ J ]`$, we need to do the path integral only once; everything else is taking derivatives, which is much simpler.

**10.2.3 The Generating Functional as a Vacuum Expectation Value**

<sup>[▶ 14:32](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=872s)</sup>

Alternatively, we can write

<a id="eq-10.16"></a>

```math
\frac{Z [ J ]}{Z_{0}} = \langle 0 | \, T \Big( e^{i \int dt \, J ( t ) \, \hat{x} ( t )} \Big) \, | 0 \rangle . \qquad \text{(10.16)}
```

As mentioned before, in the formula [(10.3)](#eq-10.3) the $`X`$ can in principle be anything. In the path integral [(10.10)](#eq-10.10) we write the exponential of the sum as a product of two exponentials, $`e^{i S}`$ and $`e^{i \int J x}`$, and treat the second one as $`X`$. That gives [(10.16)](#eq-10.16).

What does the time ordering of an exponential mean? Imagine expanding the exponential in a power series. Each term is a polynomial in $`\hat{x}`$, and we time-order each term. The integrations and $`J`$ are c-numbers and can be taken out of the expectation value, so that the $`\hat{x}`$'s are grouped together between the vacua. The first term is $`1`$, the next one contains the one-point function, and the $`n`$-th term (the $`n !`$ is the one of the expansion of the exponential) contains $`G_{n}`$:

<a id="eq-10.17"></a>

```math
\begin{aligned} \frac{Z [ J ]}{Z_{0}} &= 1 + i \int dt \; J ( t ) \, \langle 0 | \hat{x} ( t ) | 0 \rangle + \cdots \\ &= \sum_{n = 0}^{\infty} \frac{i^{n}}{n !} \int dt_{1} \cdots dt_{n} \; G_{n} ( t_{1} , \ldots , t_{n} ) \, J ( t_{1} ) \cdots J ( t_{n} ) . \end{aligned} \qquad \text{(10.17)}
```

In the future we will often just compute the object $`Z [ J ] / Z_{0}`$. It gives us the generating functional of the correlation functions, and we obtain the correlation functions from it by taking derivatives.

From the questions:

- Splitting the exponential into $`e^{i S}`$ and $`e^{i \int J x}`$ produces no commutator terms: in the path integral, $`S`$ and $`x`$ are always just ordinary functions. It is the other side of [(10.16)](#eq-10.16) that is written in operator form, with operators sandwiched between the ground state, and there the ordering does matter.
- In [(10.15)](#eq-10.15) the order of the derivatives does not matter: $`J`$ is an ordinary function, $`Z [ J ]`$ is just a functional of it, and the derivatives commute. This agrees with the left-hand side: $`G_{n}`$ is a completely symmetric function of $`t_{1} , \ldots , t_{n}`$, because under the time ordering it does not matter in which order the operators are written.

<a id="s-10-3"></a>

## 10.3 Example: The Harmonic Oscillator

<sup>[▶ 21:31](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=1291s)</sup>

To illustrate how this works, we look at an explicit example. Almost always, the harmonic oscillator is a good example.

**10.3.1 The Action with $`\epsilon`$**

We take $`m = 1`$ and call the frequency $`\omega_{0}`$:

<a id="eq-10.18"></a>

```math
S = \int_{- \infty}^{+ \infty} dt \, \left( \frac{1}{2} \dot{x}^{2} - \frac{1}{2} \omega_{0}^{2} x^{2} \right) . \qquad \text{(10.18)}
```

We are interested in computing $`Z [ J ]`$, or $`Z [ J ] / Z_{0}`$, for this action. (A side remark: for $`G_{n}`$ we need only $`n`$ values of $`t`$. Away from them we can take $`J`$ to be whatever we like, so we can always take $`J \to 0`$ at $`t \to \pm \infty`$, which helps the integrals to converge.)

First we need to understand what $`S_{\epsilon}`$ is. The Hamiltonian of the harmonic oscillator, and what the replacement [(10.5)](#eq-10.5) makes of it, are

<a id="eq-10.19"></a>

```math
H = \frac{p^{2}}{2 m} + \frac{1}{2} \omega_{0}^{2} x^{2} \; \to \; \frac{p^{2}}{2 m} ( 1 - i \epsilon ) + \frac{1}{2} \omega_{0}^{2} x^{2} ( 1 - i \epsilon ) : \qquad \text{(10.19)}
```

both terms are multiplied by $`1 - i \epsilon`$. The Lagrangian and the Hamiltonian are related by the Legendre transform, so to obtain the corresponding action we transform back to the Lagrangian. This is a trivial exercise, and one finds

<a id="eq-10.20"></a>

```math
L_{\epsilon} = \frac{1}{2} \dot{x}^{2} ( 1 + i \epsilon ) - \frac{1}{2} \omega_{0}^{2} x^{2} ( 1 - i \epsilon ) . \qquad \text{(10.20)}
```

The potential term essentially does not change. In the kinetic term, going from $`p`$ to $`\dot{x}`$ involves an inversion, and $`1 - i \epsilon`$ becomes $`1 + i \epsilon`$.

> [!NOTE]
> **Note by Claude.** The exercise, with $`m = 1`$ as in [(10.18)](#eq-10.18) (the board keeps the $`m`$ in [(10.19)](#eq-10.19)): from $`H_{\epsilon} = ( 1 - i \epsilon ) \left( \tfrac{1}{2} p^{2} + \tfrac{1}{2} \omega_{0}^{2} x^{2} \right)`$ one has $`\dot{x} = \partial H_{\epsilon} / \partial p = ( 1 - i \epsilon ) \, p`$, so $`L_{\epsilon} = p \dot{x} - H_{\epsilon} = \dfrac{\dot{x}^{2}}{2 ( 1 - i \epsilon )} - \tfrac{1}{2} \omega_{0}^{2} x^{2} ( 1 - i \epsilon )`$, and $`1 / ( 1 - i \epsilon ) = 1 + i \epsilon`$ to first order in $`\epsilon`$.

We now bring this into a more convenient form. As always, we treat the action as two $`x`$'s that sandwich a differential operator. Integrating by parts,

<a id="eq-10.21"></a>

```math
\begin{aligned} L_{\epsilon} &= - \frac{1}{2} \, x \left( \partial_{t}^{2} + \omega_{0}^{2} - i \epsilon \, \omega_{0}^{2} + i \epsilon \, \partial_{t}^{2} \right) x + \text{total derivative} \\ &= - \frac{1}{2} \, x \left( \partial_{t}^{2} + \omega_{0}^{2} - i \epsilon \right) x . \end{aligned} \qquad \text{(10.21)}
```

The total derivative always vanishes, because we always impose the boundary condition that $`x`$ goes to zero at $`t = \pm \infty`$. For the second line, look at the two terms with $`\epsilon`$. First, $`\omega_{0}^{2}`$ is just a positive number; multiplied by the infinitesimal $`\epsilon`$ it is still a positive infinitesimal, so we can simply call $`i \epsilon \, \omega_{0}^{2}`$ again $`i \epsilon`$. Second, $`\partial_{t}^{2}`$ is a negative definite operator: after a Fourier transform, a single $`\partial_{t}`$ gives a factor $`i \omega`$, so $`\partial_{t}^{2}`$ gives $`- \omega^{2}`$. So $`i \epsilon \, \partial_{t}^{2}`$ is $`i \epsilon`$ times a negative number, and this too is just $`- i \epsilon`$. Any positive number that multiplies $`\epsilon`$ still gives $`\epsilon`$, because $`\epsilon`$ is just a small number.

As we did before, we introduce a second time $`t'`$ and a delta function, and write the action in the form

<a id="eq-10.22"></a>

```math
S_{\epsilon} [ x ( t ) ] = - \frac{1}{2} \int dt \, dt' \; x ( t ) \, K ( t , t' ) \, x ( t' ) , \qquad \text{(10.22)}
```

<a id="eq-10.23"></a>

```math
K ( t , t' ) = \delta ( t - t' ) \left( \partial_{t'}^{2} + \omega_{0}^{2} - i \epsilon \right) . \qquad \text{(10.23)}
```

Again the action has a matrix structure, and it now depends on $`\epsilon`$.

> [!NOTE]
> **Note by Claude.** In [(10.23)](#eq-10.23) the index of the derivative is small on the board and could be read as $`t`$ or as $`t'`$; the lecturer says "partial $`t`$ prime squared". Either way $`K`$ is the kernel of the operator $`\partial_{t}^{2} + \omega_{0}^{2} - i \epsilon`$ of [(10.21)](#eq-10.21): under the integrals of [(10.22)](#eq-10.22) the delta function sets $`t' = t`$.

From the questions: why go to the Hamiltonian to put in the $`1 - i \epsilon`$? Because that was our rule: to derive [(10.3)](#eq-10.3) we used the trick [(10.5)](#eq-10.5), which is a statement about $`H`$. Here we want to know how it translates into the behavior of the action.

**10.3.2 The Gaussian Integrals**

<sup>[▶ 29:49](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=1789s)</sup>

Now we are ready to evaluate the path integrals. First $`Z_{0}`$. It is the Gaussian integral we discussed before,

<a id="eq-10.24"></a>

```math
Z_{0} = \int Dx \; \exp \left[ - \frac{i}{2} \, x \cdot K \cdot x \right] = \frac{C}{\sqrt{\det K}} , \qquad \text{(10.24)}
```

where $`x \cdot K \cdot x`$ is a shorthand notation for the two integrals in [(10.22)](#eq-10.22), and $`C`$ is some constant. As we said before, $`C`$ is typically divergent, and so is $`\det K`$. Previously we said that this will not matter; now we will see it explicitly.

$`Z [ J ]`$ is the same integral with the additional term,

<a id="eq-10.25"></a>

```math
Z [ J ] = \int Dx \; \exp \left[ - \frac{i}{2} \, x \cdot K \cdot x + i \, J \cdot x \right] , \qquad \text{(10.25)}
```

where again in simplified notation $`J \cdot x = \int dt \, J ( t ) \, x ( t )`$: we view the integration as a huge sum, a product of vectors. If this were a finite-dimensional integral, we would know how to do it: it is just a Gaussian with a linear piece. So the rule is to treat it as a finite-dimensional integral, write down the answer for the finite-dimensional integral, and then translate the answer into the language of functions.

Let us recall the standard story for the finite-dimensional integral. The linear term is included by completing the square; what is left is the original Gaussian integral, and the completed square leaves an additional term:

<a id="eq-10.26"></a>

```math
\int dx_{1} \cdots dx_{n} \; e^{- \frac{1}{2} x_{i} A_{i j} x_{j} + J_{i} x_{i}} = \frac{( 2 \pi )^{n / 2}}{\sqrt{\det A}} \; e^{\frac{1}{2} J_{i} ( A^{- 1} )_{i j} J_{j}} . \qquad \text{(10.26)}
```

The prefactor comes from doing the Gaussian integral. We have the infinite-dimensional version of this integral and can write down the result immediately, copying [(10.26)](#eq-10.26) and putting in the factors of $`i`$:

<a id="eq-10.27"></a>

```math
\begin{aligned} Z [ J ] &= \frac{C}{\sqrt{\det K}} \, \exp \left[ \frac{i}{2} \, J \cdot K^{- 1} \cdot J \right] \\ &= \frac{C}{\sqrt{\det K}} \, \exp \left[ \frac{i}{2} \int dt \, dt' \; J ( t ) \, K^{- 1} ( t , t' ) \, J ( t' ) \right] . \end{aligned} \qquad \text{(10.27)}
```

The prefactor is exactly the same as in [(10.24)](#eq-10.24), because it comes from doing the Gaussian integral as if $`J`$ were not there.

> [!NOTE]
> **Note by Claude.** The factors of $`i`$: [(10.25)](#eq-10.25) is [(10.26)](#eq-10.26) with $`A \to i K`$ and $`J \to i J`$, and then $`\tfrac{1}{2} \, ( i J ) \cdot ( i K )^{- 1} \cdot ( i J ) = \tfrac{i}{2} \, J \cdot K^{- 1} \cdot J`$.

Here $`K^{- 1}`$ is to be understood as the inverse of $`K`$, defined by

<a id="eq-10.28"></a>

```math
\int dt' \; K ( t , t' ) \, K^{- 1} ( t' , t'' ) = \delta ( t - t'' ) . \qquad \text{(10.28)}
```

This is again the generalization to functions of the matrix case; it is like the matrix product

<a id="eq-10.29"></a>

```math
K_{m n} \, K_{n k}^{- 1} = \delta_{m k} . \qquad \text{(10.29)}
```

The sum over $`n`$ is translated into the integral over $`t'`$; $`t`$ corresponds to $`m`$, $`t''`$ to $`k`$, and the delta function to $`\delta_{m k}`$.

The physical object is $`Z [ J ]`$ divided by $`Z_{0}`$: to get an expectation value we always need to divide by $`Z_{0}`$. In the ratio the prefactor of [(10.27)](#eq-10.27) cancels against that of [(10.24)](#eq-10.24), so it does not matter:

<a id="eq-10.30"></a>

```math
\frac{Z [ J ]}{Z_{0}} = \exp \left[ \frac{i}{2} \, J \cdot K^{- 1} \cdot J \right] . \qquad \text{(10.30)}
```

This is the physical quantity. When we expand it in powers of $`J`$, the coefficients give the correlation functions; or we can just take derivatives. It is our final result for the harmonic oscillator, except that we still have to invert $`K`$.

From the questions: $`C`$ and $`\det K`$ can both be infinite, but their ratio $`C / \sqrt{\det K}`$ is not for that reason meaningless or equal to one. As you do in [problem set 5](47-problem-set-5.md) for the free particle, the ratio can be calculated and is a finite number, even though both are infinite; the same holds for the harmonic oscillator. The key thing, however, is that we do not need to worry about these factors: in [(10.30)](#eq-10.30) they just cancel.

**10.3.3 The Feynman Function**

<sup>[▶ 39:44](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=2384s)</sup>

Before we invert $`K`$, we can ask whether there is a physical interpretation of $`K^{- 1}`$.

First, [(10.30)](#eq-10.30) shows immediately, without calculation, that the vacuum one-point function of $`x`$ is zero. For the one-point function we take one derivative with respect to $`J`$. Since the exponent is quadratic in $`J`$, the derivative brings down a factor of $`J`$, and when we set $`J = 0`$ the result vanishes. This is consistent with our expectation: in the harmonic oscillator $`\hat{x}`$ involves $`a`$ and $`a^{\dagger}`$, and sandwiched between two vacua it gives zero.

The first non-vanishing function is the two-point function. By definition it is the Feynman function, because it is a time-ordered product:

<a id="eq-10.31"></a>

```math
G_{F} ( t , t' ) = G_{2} = \frac{1}{Z_{0}} \, \frac{1}{i^{2}} \, \frac{\delta^{2} Z [ J ]}{\delta J ( t ) \, \delta J ( t' )} \bigg|_{J = 0} = - i \, K^{- 1} ( t , t' ) . \qquad \text{(10.31)}
```

The last step follows from [(10.30)](#eq-10.30). The first derivative brings down a factor of $`K^{- 1}`$ times $`J`$. The second derivative can do two things: it can act on the exponential again, or it can act on the factor of $`J`$ that the first one brought down. It has to act on that factor: if any free $`J`$ is left, the result is zero when we set $`J = 0`$. So both derivatives act on the two $`J`$'s that come together, and what remains is $`K^{- 1}`$.

So we have learned something nice: $`K^{- 1}`$ is the Feynman function,

<a id="eq-10.32"></a>

```math
K^{- 1} ( t , t' ) = i \, G_{F} ( t , t' ) , \qquad \text{(10.32)}
```

the harmonic-oscillator version of the Feynman function that we defined before for the field theory. With it,

<a id="eq-10.33"></a>

```math
\frac{Z [ J ]}{Z_{0}} = \exp \left[ - \frac{1}{2} \, J \cdot G_{F} \cdot J \right] = \exp \left[ - \frac{1}{2} \int dt \, dt' \; J ( t ) \, G_{F} ( t , t' ) \, J ( t' ) \right] . \qquad \text{(10.33)}
```

This is a very important equation. Everything is determined by $`G_{F}`$.

**A consistency check.** Previously we found that $`G_{F}`$ satisfies a certain differential equation. Here $`K^{- 1}`$ also satisfies a differential equation: from the form [(10.23)](#eq-10.23) of $`K`$ and the definition [(10.28)](#eq-10.28) of its inverse (the equations marked $`( * )`$ and $`( * * )`$ on the board),

<a id="eq-10.34"></a>

```math
\left( \partial_{t}^{2} + \omega_{0}^{2} - i \epsilon \right) K^{- 1} ( t , t' ) = \delta ( t - t' ) . \qquad \text{(10.34)}
```

If we plug in [(10.32)](#eq-10.32), this becomes $`\left( \partial_{t}^{2} + \omega_{0}^{2} - i \epsilon \right) G_{F} ( t , t' ) = - i \, \delta ( t - t' )`$, which is exactly the equation of the Feynman propagator that we had before (equation [(6.19)](09a-lecture-6-notes.md#eq-6.19) of Lecture 6), except that here there are no spatial derivatives. In particular, the $`i \epsilon`$ is precisely the $`i \epsilon`$ that we needed to define the Feynman propagator. The $`i \epsilon`$ prescription, which we previously used as a trick to define the Feynman propagator, is automatically recovered by the procedure $`H \to H ( 1 - i \epsilon )`$. Everything is consistent, which is very nice.

In momentum (here: frequency) space,

<a id="eq-10.35"></a>

```math
G_{F} ( \omega ) = \frac{i}{\omega^{2} - \omega_{0}^{2} + i \epsilon} . \qquad \text{(10.35)}
```

Compare this with our previous expression for the Feynman function of the field theory, $`G_{F} ( k ) = - i / ( k^{2} + m^{2} - i \epsilon )`$ with $`k^{2} = - \omega^{2} + \vec{k}^{2}`$ ([Lecture 7](10-lecture-7-interacting-theories-and-s-matrix.md)): when we set $`\vec{k}`$ to zero and replace $`m^{2}`$ by $`\omega_{0}^{2}`$, it is exactly [(10.35)](#eq-10.35).

**10.3.4 All $`n`$-Point Functions: Wick's Theorem**

<sup>[▶ 48:21](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=2901s)</sup>

Now we can work out all the $`n`$-point functions. From the way we found the one-point function, we can immediately conclude that for general odd $`n`$

<a id="eq-10.36"></a>

```math
G_{n} = 0 \qquad ( n \text{ odd} ) . \qquad \text{(10.36)}
```

The reason is the following. The $`J`$'s are always paired in the exponent of [(10.33)](#eq-10.33): a derivative that acts on the exponential brings down another $`J`$. Since in the end we set $`J = 0`$, all the $`J`$'s brought down from the exponential have to be removed by further derivatives, and that means that $`n`$ has to be even. If $`n`$ is odd, there is always one $`J`$ left, and the result is zero at $`J = 0`$. This is also consistent with our experience with the harmonic oscillator: an odd number of $`\hat{x}`$'s is an odd number of $`a`$'s and $`a^{\dagger}`$'s, and there is no way for them to annihilate each other between two vacua.

For even $`n`$ there is also a simple answer. For the result not to be zero, all the $`\hat{x}`$'s have to be paired:

<a id="eq-10.37"></a>

```math
G_{n} = \langle 0 | \, T \big( \hat{x} ( t_{1} ) \cdots \hat{x} ( t_{n} ) \big) \, | 0 \rangle = \sum \, \text{all possible contractions between the } \hat{x} ( t_{i} ) \text{'s} \qquad ( n \text{ even} ) . \qquad \text{(10.37)}
```

By a contraction between $`\hat{x} ( t_{i} )`$ and $`\hat{x} ( t_{j} )`$, drawn as a bracket that joins the two, we mean

<a id="eq-10.38"></a>

```math
\underbracket{\hat{x} ( t_{i} ) \, \hat{x} ( t_{j} )} \equiv G_{F} ( t_{i} , t_{j} ) . \qquad \text{(10.38)}
```

So we pair all the $`\hat{x}`$'s; each pair is a contraction and gives a Feynman function; and we sum over all possible ways of pairing them.

In the early days of quantum field theory, when there was no path integral, showing this was non-trivial. Imagine working out the time-ordered product directly: for an $`n`$-point function one has to write down all the possible orderings of the times, and there are many, many pieces. Yet in the end the result is very simple: the sum over all possible contractions, each pair being a time-ordered two-point function. Without the path integral this is a highly non-trivial result. It was first proved by Wick, and is called **Wick's theorem**. With the path integral, it is a trivial consequence of the fact that the exponent of $`Z [ J ] / Z_{0}`$ is quadratic in $`J`$.

**Example: the four-point function.** We draw four dots for the four points and sum over all pairings between them; each pairing gives a product of Feynman propagators. We can pair $`1`$ with $`2`$ and $`3`$ with $`4`$; $`1`$ with $`3`$ and $`2`$ with $`4`$; or $`1`$ with $`4`$ and $`2`$ with $`3`$.

![Figure 10.1](images/notes-lec10-fig1.svg)

_Figure 10.1: The three ways of pairing four points, and the four-point function as the sum of the three products of Feynman functions (board at ▶ 56:00)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 56:00](images/notes-lec10-fig1.png)

</details>

In terms of expressions,

<a id="eq-10.39"></a>

```math
G_{4} = G_{F} ( t_{1} , t_{2} ) \, G_{F} ( t_{3} , t_{4} ) + G_{F} ( t_{1} , t_{3} ) \, G_{F} ( t_{2} , t_{4} ) + G_{F} ( t_{1} , t_{4} ) \, G_{F} ( t_{2} , t_{3} ) . \qquad \text{(10.39)}
```

From the questions:

- The operators in $`G_{n}`$ are time-ordered, and still one sums over all the pairings, not only over one of them. That is the content of the theorem. If one writes down the orderings explicitly, the expression is rather complicated; the magic is that in the end everything can be grouped into products of Feynman functions.
- At a given time the position of the harmonic oscillator in its ground state has a Gaussian distribution. This is consistent with [(10.39)](#eq-10.39): the fourth moment of a Gaussian is certainly not zero. For a Gaussian, all higher moments can be expressed in terms of the second one, and this is exactly what the formula shows. If all the times are set equal, every $`G_{F}`$ is the same, and the terms just add up to a multiple of $`G_{F}^{2}`$. (Do this exercise yourself.)

<a id="s-10-4"></a>

## 10.4 Time-Ordered Functions in Field Theory

<sup>[▶ 59:13](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=3553s)</sup>

With this preparation in quantum mechanics, we can move to field theory immediately. The only thing we need to do is to change the notation: we replace the dynamical variables of quantum mechanics by the appropriate dynamical variables of field theory. That is it.

**10.4.1 The Generating Functional**

In field theory we consider the $`n`$-point function

<a id="eq-10.40"></a>

```math
G_{n} ( x_{1} , \ldots , x_{n} ) = \langle \Omega | \, T \big( \underbrace{\phi ( x_{1} ) \cdots \phi ( x_{n} )}_{X} \big) \, | \Omega \rangle , \qquad \text{(10.40)}
```

where $`x_{1} , \ldots , x_{n}`$ now denote spacetime points, and $`| \Omega \rangle`$ is, as we called it previously, the vacuum of the interacting theory. Replacing $`Dx`$ by $`D \phi`$, we can immediately write down the answer:

<a id="eq-10.41"></a>

```math
G_{n} ( x_{1} , \ldots , x_{n} ) = \frac{\int D \phi \; X \, e^{i S [ \phi ]}}{\int D \phi \; e^{i S [ \phi ]}} . \qquad \text{(10.41)}
```

Again the time runs from $`- \infty`$ to $`+ \infty`$, and the boundary conditions for the path integrals are

<a id="eq-10.42"></a>

```math
\phi ( t , \vec{x} ) \to 0 \quad \text{as } t \to \pm \infty , \qquad \phi ( t , \vec{x} ) \to 0 \quad \text{as } | \vec{x} | \to \infty . \qquad \text{(10.42)}
```

The first one is the analog of [(10.4)](#eq-10.4): remember that $`\vec{x}`$ is just a label, and we require each of the variables it labels to go to zero at $`t \to \pm \infty`$. The second one, that the field also goes to zero at spatial infinity, is what we normally assume in field theory, often just for convenience, so that the integrals have a well-defined behavior. Physically it means that infinitely far away the fields are not excited: we are interested only in physical excitations in a finite region.

Again we introduce a generating functional by copying the previous formula and changing the notation. The source $`J`$ is now integrated with $`\phi`$ over all spacetime points:

<a id="eq-10.43"></a>

```math
Z [ J ] = \int D \phi \; e^{i S [ \phi ] + i \int d^{4} x \, J ( x ) \, \phi ( x )} . \qquad \text{(10.43)}
```

Similarly,

<a id="eq-10.44"></a>

```math
\frac{Z [ J ]}{Z_{0}} = \langle \Omega | \, T \exp \left( i \int d^{4} x \; J ( x ) \, \phi ( x ) \right) | \Omega \rangle , \qquad Z_{0} = Z [ J = 0 ] , \qquad \text{(10.44)}
```

where $`Z_{0}`$ is again the integral without any $`X`$, that is, without any $`J`$. The time-ordered exponential is to be understood as before: expand it in a power series, which gives powers of $`\phi`$, and order those $`\phi`$'s by time; the integrations and $`J`$ can be pulled outside the expectation value.

This immediately gives a general prescription for calculating the $`n`$-point functions in any scalar theory. We did not even have to specify the precise form of the action; everything just carries through, and the formula also applies to an interacting theory. It is very general. This is the power of the path integral formalism: once one has understood the quantum-mechanical case, going to quantum field theory is automatic.

**10.4.2 The Free Field Theory**

<sup>[▶ 1:06:34](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=3994s)</sup>

Before the interacting case, we look at the free field theory. It is almost identical to the harmonic oscillator, because the path integral of the free theory is also a quadratic, Gaussian integral. We again just need to replace some notation. Consider

<a id="eq-10.45"></a>

```math
\mathcal{L}_{0} = - \frac{1}{2} \partial_{\mu} \phi \, \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} , \qquad \text{(10.45)}
```

without any cubic or higher power terms. (The subscript $`0`$ means the free theory, because later we will do the interacting theory.) Integrating by parts, the action can again be written as

<a id="eq-10.46"></a>

```math
S = - \frac{1}{2} \int d^{4} x \, d^{4} x' \; \phi ( x ) \, K ( x , x' ) \, \phi ( x' ) \equiv - \frac{1}{2} \, \phi \cdot K \cdot \phi , \qquad \text{(10.46)}
```

with

<a id="eq-10.47"></a>

```math
K ( x , x' ) = \left( - \partial^{2} + m^{2} - i \epsilon \right) \delta^{( 4 )} ( x - x' ) . \qquad \text{(10.47)}
```

The $`\epsilon`$ again comes from [(10.5)](#eq-10.5); if one works it through, it is just $`- i \epsilon`$. The only difference from the harmonic oscillator is that the integration over $`t`$ is changed into an integration over the full spacetime; everything else is the same. $`Z [ J ]`$ is again given by a Gaussian integral. Writing $`J \cdot \phi`$ for the source term of [(10.43)](#eq-10.43),

<a id="eq-10.48"></a>

```math
Z [ J ] = \int D \phi \; e^{- \frac{i}{2} \phi \cdot K \cdot \phi + i J \cdot \phi} = \frac{C}{\sqrt{\det K}} \, \exp \left[ \frac{i}{2} \, J \cdot K^{- 1} \cdot J \right] , \qquad \frac{C}{\sqrt{\det K}} = Z_{0} , \qquad \text{(10.48)}
```

with some other constant $`C`$. Everything is exactly the same; the prefactor is $`Z_{0}`$, and again it cancels in the ratio. Again we find

<a id="eq-10.49"></a>

```math
K^{- 1} ( x , x' ) = i \, G_{F} ( x , x' ) : \qquad \text{(10.49)}
```

the $`i \epsilon`$ prescription of [(10.47)](#eq-10.47), $`m^{2} \to m^{2} - i \epsilon`$, is precisely what we did before for the Feynman function. The final answer is exactly the same as [(10.33)](#eq-10.33), with the integrals over $`t`$ replaced by integrals over $`d^{4} x`$:

<a id="eq-10.50"></a>

```math
\frac{Z [ J ]}{Z_{0}} = e^{- \frac{1}{2} J \cdot G_{F} \cdot J} . \qquad \text{(10.50)}
```

If we calculate the $`n`$-point functions, we get the identical structure as for the harmonic oscillator: **Wick's theorem** goes through. The only difference is that $`G_{F} ( t_{1} , t_{2} )`$ is replaced by $`G_{F} ( x_{1} , x_{2} )`$, and so on. To save time, we do not copy the formulas again.

From the questions: the condition that $`\phi`$ goes to zero at infinity ensures that everything vanishes at the boundary when we integrate by parts. It is a boundary condition on the fields in the path integral, where we integrate over all possible ordinary functions of spacetime. It is not a statement about the plane-wave solution for $`\phi`$ of a few lectures ago: that was an operator equation, with $`a`$ and $`a^{\dagger}`$ in it.

<a id="s-10-5"></a>

## 10.5 Interacting Theories

<sup>[▶ 1:14:19](https://www.youtube.com/watch?v=PjOoLqEy1Vs&t=4459s)</sup>

For the last few minutes, we venture a little into interactions. We have our master formula, and can ask what happens in the interacting case. Consider a Lagrangian that is $`\mathcal{L}_{0}`$ plus some polynomial of higher power; the simplest case is the $`\phi^{4}`$ term we discussed before:

<a id="eq-10.51"></a>

```math
\mathcal{L} = \mathcal{L}_{0} - \frac{\lambda}{4 !} \phi^{4} = \mathcal{L}_{0} + \mathcal{L}_{I} ( \phi ) . \qquad \text{(10.51)}
```

What we do will not depend on the detailed form of the interaction, so we just write $`\mathcal{L}_{I}`$: imagine some interaction terms that depend on $`\phi`$. Similarly, the Hamiltonian is the Hamiltonian of the free theory plus an interacting one. For simplicity we take $`\mathcal{L}_{I}`$, as in this example, to depend only on $`\phi`$ and not on the time derivative of $`\phi`$. Then the Legendre transform from $`L`$ to $`H`$ does not change this term, and there is a very simple relation between the interaction terms of the Lagrangian and of the Hamiltonian:

<a id="eq-10.52"></a>

```math
H = H_{0} + H_{I} , \qquad H_{I} = - \int d^{3} x \; \mathcal{L}_{I} . \qquad \text{(10.52)}
```

We also write the total action as the free part plus the interacting part,

<a id="eq-10.53"></a>

```math
S [ \phi ] = S_{0} [ \phi ] + S_{I} [ \phi ] , \qquad S_{I} = \int d^{4} x \; \mathcal{L}_{I} = - \int dt \; H_{I} . \qquad \text{(10.53)}
```

This is just to set things up. We want to calculate the $`n`$-point function [(10.40)](#eq-10.40) again. There is only time left for the basic idea; we will elaborate next time.

We use the formula [(10.41)](#eq-10.41). The integrals are now not doable: once there are non-quadratic terms in the exponent, we do not know how to do the integral. We do not know how to do it even for a one-dimensional integral, not to mention a path integral; we do not know how to do it for the oscillator of quantum mechanics either, and it is the same for field theory. But, as we said before, even though we cannot do the integral, we can treat it perturbatively. We treat $`S_{0}`$ as the main term, take $`\lambda`$ to be small, and expand in a power series in $`\lambda`$:

<a id="eq-10.54"></a>

```math
G_{n} = \frac{\int D \phi \; X \, e^{i S}}{\int D \phi \; e^{i S}} = \frac{\int D \phi \; X \, e^{i S_{0}} \, e^{i S_{I}}}{\int D \phi \; e^{i S_{0} + i S_{I}}} = \frac{\langle 0 | \, T \big( X \, e^{i S_{I}} \big) \, | 0 \rangle}{\langle 0 | \, T \big( e^{i S_{I}} \big) \, | 0 \rangle} . \qquad \text{(10.54)}
```

When we expand $`e^{i S_{I}}`$ in a power series, we are essentially reducing everything to path integrals of the free theory. Both the numerator and the denominator can be viewed as path integrals of the free theory, with $`e^{i S_{0}}`$ as the weight and everything else as the thing whose expectation value is taken. In the last expression $`| 0 \rangle`$ is therefore the vacuum of the **free theory**, and the correlation functions are those of the free theory.

> [!NOTE]
> **Note by Claude.** The last step of [(10.54)](#eq-10.54) divides the numerator and the denominator by the free $`Z_{0} = \int D \phi \, e^{i S_{0}}`$. Each of them is then a ratio of the form [(10.41)](#eq-10.41) for the free theory, with $`X \, e^{i S_{I}}`$ or $`e^{i S_{I}}`$ in the place of $`X`$. With $`S_{I} = - \int dt \, H_{I}`$ from [(10.53)](#eq-10.53), the result is formula (3) of the notes at the head of [problem set 6](49-problem-set-6.md).

We evaluate such free-theory correlation functions by expanding $`e^{i S_{I}}`$ in a power series. Everything becomes a Taylor expansion inside the integral, which is very simple: no fancy techniques are needed, only first-year calculus. What one gets from the expansion is still something very complicated. One can then use diagrammatic rules to simplify it: these are the **Feynman diagrams**. Next time we will talk about Feynman diagrams, to simplify this kind of expansion in power series.

---

[← Lecture 9 Notes](12a-lecture-9-notes.md) · [Contents](00-contents.md) · [Lecture 10: transcript](13-lecture-10-time-ordered-correlation-functions-in-field-theory.md) · [Lecture 11 Notes →](14a-lecture-11-notes.md)
